//! Les paquets que l'on publie : reconnaître celui d'où vient une copie, et la
//! remplacer par un plus récent.

use anyhow::{Context as _, Result, bail, ensure};
use std::{
    ffi::OsStr,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// D'où vient une copie de l'application, et ce qu'il faut remplacer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Package {
    /// L'installateur Windows, qui retrouve lui-même le dossier.
    Setup,
    /// Un seul fichier : l'exécutable portable de Windows, ou une AppImage.
    Portable(PathBuf),
    /// Le paquet Debian, et l'exécutable qu'il a posé.
    Deb(PathBuf),
    /// Le dossier `.app` de macOS.
    App(PathBuf),
}

/// Ce qui reste à faire une fois le paquet installé.
#[derive(Debug, PartialEq, Eq)]
pub enum Installed {
    /// Quitter et ouvrir ce chemin.
    Relaunch(PathBuf),
    /// Quitter : l'installateur attend, puis rouvre l'application.
    Quit,
    /// Rien : la personne a refusé de donner son mot de passe.
    Declined,
}

impl Package {
    pub(super) fn of_this_copy() -> Option<Self> {
        let exe = std::env::current_exe().ok()?;
        let package = if cfg!(target_os = "windows") {
            Self::on_windows(&exe)
        } else if cfg!(target_os = "macos") {
            Self::on_macos(&exe)
        } else {
            let variable = |name| std::env::var_os(name).map(PathBuf::from);
            Self::on_linux(&exe, variable("APPDIR"), variable("APPIMAGE"))
        }?;
        if let Package::Portable(file) = &package {
            // Laissé par la mise à jour précédente, qui ne pouvait pas
            // supprimer un programme en cours d'exécution.
            _ = fs::remove_file(beside(file, "old"));
        }
        Some(package)
    }

    fn on_windows(exe: &Path) -> Option<Self> {
        let folder = exe.parent()?;
        if folder.join("uninstall.exe").is_file() {
            return Some(Package::Setup);
        }
        // `target/release`, où Cargo vient de compiler.
        let built_here = folder.join("deps").is_dir();
        (!built_here && cfg!(target_arch = "x86_64")).then(|| Package::Portable(exe.into()))
    }

    fn on_macos(exe: &Path) -> Option<Self> {
        // ColorSteps.app/Contents/MacOS/colorsteps
        let app = exe.ancestors().nth(3)?;
        (app.extension() == Some(OsStr::new("app"))).then(|| Package::App(app.into()))
    }

    fn on_linux(exe: &Path, folder: Option<PathBuf>, image: Option<PathBuf>) -> Option<Self> {
        if !cfg!(target_arch = "x86_64") {
            return None;
        }
        // Un terminal lui-même en AppImage nous lègue ses variables : elles ne
        // comptent que si notre exécutable est bien dans ce dossier.
        if let (Some(folder), Some(image)) = (folder, image)
            && exe.starts_with(folder)
        {
            return Some(Package::Portable(image));
        }
        let owner = Command::new("dpkg-query")
            .arg("--search")
            .arg(exe)
            .stderr(Stdio::null())
            .output()
            .ok()?;
        // Le nom que cargo-packager tire de « ColorSteps ».
        owner
            .stdout
            .starts_with(b"color-steps:")
            .then(|| Package::Deb(exe.into()))
    }

    /// Fin du nom de fichier qui convient, dans une version publiée.
    pub(super) fn suffix(&self) -> &'static str {
        match self {
            Package::Setup => "_x64-setup.exe",
            Package::Portable(_) if cfg!(target_os = "windows") => "-portable.exe",
            Package::Portable(_) => "_x86_64.AppImage",
            Package::Deb(_) => "_amd64.deb",
            Package::App(_) if cfg!(target_arch = "aarch64") => "_aarch64.dmg",
            Package::App(_) => "_x64.dmg",
        }
    }

    pub(super) fn install(&self, file: &Path) -> Result<Installed> {
        match self {
            Package::Setup => {
                // Sans question, relance à la fin, raccourcis laissés tels quels.
                Command::new(file).args(["/P", "/R", "/NS"]).spawn()?;
                Ok(Installed::Quit)
            }
            Package::Portable(target) => {
                let fresh = beside(target, "new");
                fs::copy(file, &fresh)?;
                fs::set_permissions(&fresh, fs::metadata(target)?.permissions())?;
                swap(target, &fresh)?;
                Ok(Installed::Relaunch(target.clone()))
            }
            Package::Deb(exe) => {
                let status = Command::new("pkexec")
                    .args(["apt-get", "install", "--yes"])
                    // Une autre installation peut être en cours.
                    .args(["--option", "DPkg::Lock::Timeout=60"])
                    .arg(file)
                    .stdin(Stdio::null())
                    .status()
                    .context("pkexec")?;
                match status.code() {
                    Some(0) => Ok(Installed::Relaunch(exe.clone())),
                    // La fenêtre du mot de passe a été fermée.
                    Some(126) => Ok(Installed::Declined),
                    _ => bail!("apt-get : {status}"),
                }
            }
            Package::App(app) => {
                let fresh = beside(app, "new");
                remove(&fresh);
                copy_from_image(file, &fresh)?;
                swap(app, &fresh)?;
                Ok(Installed::Relaunch(app.clone()))
            }
        }
    }
}

/// `dossier/nom` donne `dossier/.nom.new` : sur le même disque, donc renommable.
fn beside(path: &Path, kind: &str) -> PathBuf {
    let mut name = std::ffi::OsString::from(".");
    name.push(path.file_name().unwrap_or_default());
    name.push(".");
    name.push(kind);
    path.with_file_name(name)
}

/// Met `fresh` à la place de `target`, ou laisse `target` comme il était.
///
/// Aucun système n'empêche de renommer un programme en cours d'exécution, alors
/// que Windows refuse de l'écraser.
fn swap(target: &Path, fresh: &Path) -> Result<()> {
    let old = beside(target, "old");
    remove(&old);
    fs::rename(target, &old)?;
    if let Err(error) = fs::rename(fresh, target) {
        fs::rename(&old, target)?;
        return Err(error.into());
    }
    remove(&old);
    Ok(())
}

fn remove(path: &Path) {
    _ = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
}

/// Copie l'application contenue dans une image disque.
fn copy_from_image(image: &Path, to: &Path) -> Result<()> {
    let volume = image.with_extension("volume");
    fs::create_dir_all(&volume)?;
    let mut attach = Command::new("hdiutil")
        .args(["attach", "-nobrowse", "-readonly", "-mountpoint"])
        .args([&volume, image])
        // L'image montre la licence, puis demande de l'accepter.
        .env("PAGER", "cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()?;
    if let Some(mut answer) = attach.stdin.take() {
        // Une image sans licence peut ne pas lire la réponse.
        _ = answer.write_all(b"Y\n");
    }
    let status = attach.wait()?;
    ensure!(status.success(), "hdiutil attach : {status}");

    let copied = Command::new("ditto")
        .args([&volume.join("ColorSteps.app"), to])
        .status();
    _ = Command::new("hdiutil")
        .args(["detach", "-force"])
        .arg(&volume)
        .stdout(Stdio::null())
        .status();
    let status = copied?;
    ensure!(status.success(), "ditto : {status}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_copies_are_told_apart() {
        let folder = tempfile::tempdir().unwrap();
        let exe = folder.path().join("ColorSteps-portable.exe");
        if cfg!(target_arch = "x86_64") {
            let portable = Some(Package::Portable(exe.clone()));
            assert_eq!(Package::on_windows(&exe), portable);
        }
        fs::write(folder.path().join("uninstall.exe"), "").unwrap();
        assert_eq!(Package::on_windows(&exe), Some(Package::Setup));
    }

    #[test]
    fn a_program_built_with_cargo_is_left_alone() {
        let folder = tempfile::tempdir().unwrap();
        fs::create_dir(folder.path().join("deps")).unwrap();
        let exe = folder.path().join("colorsteps");
        assert_eq!(Package::on_windows(&exe), None);
        assert_eq!(Package::on_macos(&exe), None);
        assert_eq!(Package::on_linux(&exe, None, None), None);
    }

    #[test]
    fn a_mac_copy_is_the_whole_app() {
        let app = Path::new("/Applications/ColorSteps.app");
        assert_eq!(
            Package::on_macos(&app.join("Contents/MacOS/colorsteps")),
            Some(Package::App(app.into()))
        );
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn another_appimage_is_never_taken_for_ours() {
        let find = |exe: &str| {
            let (folder, image) = ("/tmp/.mount_x".into(), "/home/a/x.AppImage".into());
            Package::on_linux(Path::new(exe), Some(folder), Some(image))
        };
        let ours = Package::Portable("/home/a/x.AppImage".into());
        assert_eq!(find("/tmp/.mount_x/usr/bin/colorsteps"), Some(ours));
        assert_eq!(find("/opt/elsewhere/colorsteps"), None);
    }

    #[test]
    fn a_portable_copy_is_replaced_in_place() {
        let folder = tempfile::tempdir().unwrap();
        let (target, file) = (folder.path().join("a b.exe"), folder.path().join("fresh"));
        fs::write(&target, "ancien").unwrap();
        fs::write(&file, "nouveau").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let installed = Package::Portable(target.clone()).install(&file).unwrap();
        assert_eq!(installed, Installed::Relaunch(target.clone()));
        assert_eq!(fs::read_to_string(&target).unwrap(), "nouveau");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&target).unwrap().permissions().mode() & 0o777,
                0o755
            );
        }
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 2);
    }

    #[test]
    fn a_failed_swap_puts_the_old_copy_back() {
        let folder = tempfile::tempdir().unwrap();
        let target = folder.path().join("app");
        fs::write(&target, "ancien").unwrap();
        assert!(swap(&target, &folder.path().join("absent")).is_err());
        assert_eq!(fs::read_to_string(&target).unwrap(), "ancien");
    }
}

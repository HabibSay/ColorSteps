//! La mise à jour de bout en bout : un vrai serveur, de vrais fichiers.

use colorsteps::{
    changelog,
    session::Session,
    ui::{self, Language, Workspace},
    update::{Installed, Package, Updates},
};
use gpui_kit::{
    AnyWindowHandle, AppContext, TestAppContext, component::Root, px, size, test::TestWindowExt,
};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    path::{Path, PathBuf},
};

/// Sert chaque chemin à qui le demande, jusqu'à la fin du test.
fn serve(files: impl FnOnce(&str) -> HashMap<&'static str, Vec<u8>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let files = files(&address);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let request = lines.next().unwrap().unwrap();
            while !lines.next().unwrap().unwrap().is_empty() {}
            let body = files.get(request.split(' ').nth(1).unwrap());
            let status = if body.is_some() {
                "200 OK"
            } else {
                "404 Not Found"
            };
            let body = body.map(Vec::as_slice).unwrap_or_default();
            let length = body.len();
            _ = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
            );
            _ = stream.write_all(body);
        }
    });
    address
}

/// Une version 9.0.0 dont le paquet pour ce système contient `served`, annoncé
/// avec l'empreinte de `announced`.
fn release(served: &[u8], announced: &[u8]) -> String {
    release_with(served, announced, None)
}

fn release_with(served: &[u8], announced: &[u8], body: Option<&str>) -> String {
    let digest: String = Sha256::digest(announced)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    serve(|address| {
        let assets = [
            "ColorSteps-portable.exe",
            "colorsteps_9.0.0_x86_64.AppImage",
        ]
        .map(|name| {
            serde_json::json!({
                "name": name,
                "size": announced.len(),
                "digest": format!("sha256:{digest}"),
                "browser_download_url": format!("{address}/file"),
            })
        });
        let feed = serde_json::json!({ "tag_name": "v9.0.0", "body": body, "assets": assets });
        HashMap::from([
            ("/latest", feed.to_string().into_bytes()),
            ("/file", served.to_vec()),
        ])
    })
}

struct Bench {
    window: AnyWindowHandle,
    copy: PathBuf,
    folder: tempfile::TempDir,
}

impl Bench {
    /// Ouvre l'application comme si elle venait d'un fichier portable.
    fn new(server: String, cx: &mut TestAppContext) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let copy = folder.path().join("ColorSteps");
        fs::write(&copy, "ancien").unwrap();
        let updates = updates(&server, "1.0.0", Package::Portable(copy.clone()), &folder);
        cx.update(|cx| {
            gpui_kit::init(cx);
            ui::init(Language::English, cx);
        });
        let session = folder.path().join("session.json");
        let window = cx
            .open_window(size(px(980.), px(680.)), move |window, cx| {
                let view = cx.new(|cx| {
                    let mut workspace = Workspace::new(Some(session), window, cx);
                    workspace.look_for_update(|| Some(updates), cx);
                    workspace
                });
                Root::new(view, window, cx)
            })
            .into();
        cx.run_until_parked();
        Self {
            window,
            copy,
            folder,
        }
    }

    fn has(&self, id: &'static str, cx: &mut TestAppContext) -> bool {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            window.try_find(id).is_some()
        })
        .unwrap()
    }

    fn click_update(&self, cx: &mut TestAppContext) {
        self.click("update", cx);
    }

    fn click(&self, id: &'static str, cx: &mut TestAppContext) {
        cx.update_window(self.window, |_, window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    fn copy(&self) -> String {
        fs::read_to_string(&self.copy).unwrap()
    }
}

fn updates(server: &str, current: &str, package: Package, folder: &tempfile::TempDir) -> Updates {
    let downloads = folder.path().join("downloads");
    Updates::new(
        format!("{server}/latest"),
        current.parse().unwrap(),
        package,
        downloads,
    )
}

#[gpui_kit::test]
async fn two_clicks_replace_the_application_and_restart_it(cx: &mut TestAppContext) {
    let bench = Bench::new(release(b"nouveau", b"nouveau"), cx);
    bench.click_update(cx);
    assert_eq!(
        bench.copy(),
        "ancien",
        "rien ne change avant le second clic"
    );

    let restart = cx.expect_restart();
    bench.click_update(cx);
    assert_eq!(bench.copy(), "nouveau");
    assert_eq!(restart.await.unwrap().0.as_ref(), Some(&bench.copy));
    let session = Session::load(&bench.folder.path().join("session.json"));
    assert_eq!(session.version, Some(changelog::current()));
    assert_eq!(session.news_read, None);
}

#[gpui_kit::test]
async fn the_news_are_there_to_read_while_it_downloads(cx: &mut TestAppContext) {
    let body = "### Added\n- Something\n  new\n\n# Français\n\n### Ajouts\n- Du neuf\n";
    let bench = Bench::new(release_with(b"nouveau", b"nouveau", Some(body)), cx);
    assert!(!bench.has("news", cx));
    bench.click_update(cx);
    let news = cx
        .update_window(bench.window, |_, window, cx| {
            window.render_frame(cx);
            window.find("news").label().unwrap().to_owned()
        })
        .unwrap();
    assert_eq!(news, "### Added\n- Something new");

    // La fenêtre des nouveautés mène au bout de la mise à jour.
    let restart = cx.expect_restart();
    bench.click("news-update", cx);
    assert_eq!(bench.copy(), "nouveau");
    restart.await.unwrap();
    let session = Session::load(&bench.folder.path().join("session.json"));
    assert_eq!(session.news_read, Some("9.0.0".parse().unwrap()));
}

#[gpui_kit::test]
fn a_tampered_file_is_never_installed(cx: &mut TestAppContext) {
    for served in [&b"pirate!"[..], b"nouv", b"nouveau et plus"] {
        let bench = Bench::new(release(served, b"nouveau"), cx);
        bench.click_update(cx);
        assert!(bench.has("toast", cx), "l'échec est annoncé");
        // Le bouton mène alors au site, sans rien installer.
        bench.click_update(cx);
        assert_eq!(
            cx.opened_url().as_deref(),
            Some("https://colorsteps.pages.dev/#download")
        );
        assert_eq!(bench.copy(), "ancien");
    }
}

#[gpui_kit::test]
fn without_a_network_nothing_shows(cx: &mut TestAppContext) {
    let bench = Bench::new("http://127.0.0.1:1".into(), cx);
    assert!(!bench.has("update", cx));
    assert!(!bench.has("toast", cx));
}

/// Installe pour de bon la dernière version publiée. `COLORSTEPS_RELEASE`
/// contient sa description, telle que GitHub la donne.
#[test]
#[ignore = "télécharge et installe l'application"]
fn the_published_package_replaces_a_copy() {
    let feed = std::env::var("COLORSTEPS_RELEASE").unwrap();
    let version = serde_json::from_str::<serde_json::Value>(&feed).unwrap()["tag_name"]
        .as_str()
        .unwrap()
        .trim_start_matches('v')
        .to_owned();
    let server = serve(|_| HashMap::from([("/latest", feed.into_bytes())]));
    let folder = tempfile::tempdir().unwrap();
    let install = |package: Package| {
        let updates = updates(&server, "0.0.1", package, &folder);
        let update = updates.latest().unwrap().expect("une version à proposer");
        assert_eq!(update.version.to_string(), version);
        let mut percents = Vec::new();
        let file = updates.download(&update, |percent| percents.push(percent));
        let file = file.unwrap();
        assert!(percents.is_sorted() && percents.last() == Some(&100));
        updates.install(&file).unwrap()
    };
    check(install, folder.path(), &version);
}

#[cfg(target_os = "linux")]
fn check(install: impl Fn(Package) -> Installed, folder: &Path, _: &str) {
    use std::os::unix::fs::PermissionsExt;

    let copy = folder.join("ColorSteps.AppImage");
    fs::write(&copy, "ancien").unwrap();
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o755)).unwrap();
    let installed = install(Package::Portable(copy.clone()));
    assert_eq!(installed, Installed::Relaunch(copy.clone()));
    let answer = std::process::Command::new(&copy)
        .arg("--appimage-version")
        .status();
    assert!(answer.unwrap().success());
}

#[cfg(target_os = "macos")]
fn check(install: impl Fn(Package) -> Installed, folder: &Path, version: &str) {
    let app = folder.join("ColorSteps.app");
    fs::create_dir_all(app.join("Contents/ancien")).unwrap();
    let installed = install(Package::App(app.clone()));
    assert_eq!(installed, Installed::Relaunch(app.clone()));
    assert!(!app.join("Contents/ancien").exists());
    let plist = fs::read_to_string(app.join("Contents/Info.plist")).unwrap();
    assert!(plist.contains(&format!("<string>{version}</string>")));

    // macOS accepte d'ouvrir la copie remplacée.
    let open = std::process::Command::new("open").arg(&app).status();
    assert!(open.unwrap().success());
    std::thread::sleep(std::time::Duration::from_secs(5));
    let running = std::process::Command::new("pkill")
        .args(["-f", app.join("Contents/MacOS").to_str().unwrap()])
        .status();
    assert!(running.unwrap().success(), "l'application tourne");
}

#[cfg(target_os = "windows")]
fn check(install: impl Fn(Package) -> Installed, folder: &Path, _: &str) {
    use std::{process::Command, time::Duration};

    let wait_for = |what: &str, done: &dyn Fn() -> bool| {
        let ready = (0..60).any(|_| {
            std::thread::sleep(Duration::from_secs(1));
            done()
        });
        assert!(ready, "{what}");
    };
    let running = || {
        let list = Command::new("tasklist")
            .args(["/FI", "IMAGENAME eq colorsteps.exe"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&list.stdout).contains("colorsteps.exe")
    };
    let exe = dirs::data_local_dir()
        .unwrap()
        .join("ColorSteps/colorsteps.exe");
    // La première installation, puis une mise à jour par-dessus.
    for round in ["installée", "mise à jour"] {
        if exe.exists() {
            Command::new("taskkill")
                .args(["/F", "/IM", "colorsteps.exe"])
                .status()
                .unwrap();
            wait_for("l'ancienne copie s'arrête", &|| !running());
            fs::write(&exe, "ancien").unwrap();
        }
        assert_eq!(install(Package::Setup), Installed::Quit);
        wait_for(round, &|| {
            fs::metadata(&exe).is_ok_and(|file| file.len() > 1_000_000) && running()
        });
        assert!(exe.with_file_name("uninstall.exe").exists());
    }

    // Une copie portable en cours d'exécution se remplace aussi.
    let copy = folder.join("ColorSteps-portable.exe");
    fs::copy(&exe, &copy).unwrap();
    let mut old = Command::new(&copy).spawn().unwrap();
    std::thread::sleep(Duration::from_secs(3));
    assert!(old.try_wait().unwrap().is_none(), "la copie tourne");
    let installed = install(Package::Portable(copy.clone()));
    assert_eq!(installed, Installed::Relaunch(copy.clone()));
    old.kill().unwrap();
    old.wait().unwrap();
    let mut new = Command::new(&copy).spawn().unwrap();
    std::thread::sleep(Duration::from_secs(3));
    assert!(
        new.try_wait().unwrap().is_none(),
        "la nouvelle copie tourne"
    );
    new.kill().unwrap();
    new.wait().unwrap();
}

//! Mise à jour depuis les versions publiées sur GitHub.
//!
//! Tout ici attend le réseau ou le disque : à appeler hors du fil principal.

mod package;

pub use package::{Installed, Package};

use crate::changelog::Notes;
use anyhow::{Context as _, Result, ensure};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use ureq::{
    Agent,
    tls::{RootCerts, TlsConfig},
};

/// La dernière version publiée. Ni les brouillons ni les préversions.
const FEED: &str = "https://api.github.com/repos/HabibSay/ColorSteps/releases/latest";

/// De quoi mettre à jour une copie installée.
pub struct Updates {
    feed: String,
    current: Version,
    package: Package,
    folder: PathBuf,
}

/// Une version plus récente, avec le fichier qui convient à cette copie.
#[derive(Clone, Debug)]
pub struct Update {
    pub version: Version,
    pub notes: Notes,
    name: String,
    url: String,
    size: u64,
    sha256: String,
}

impl Updates {
    /// Pour la copie qui s'exécute. `None` si elle ne vient pas d'un de nos
    /// paquets : compilée à la main, par exemple.
    pub fn of_this_copy() -> Option<Self> {
        let current = Version::parse(env!("CARGO_PKG_VERSION")).ok()?;
        let folder = dirs::cache_dir()?.join("ColorSteps").join("update");
        Some(Self::new(FEED, current, Package::of_this_copy()?, folder))
    }

    /// `folder` reçoit les téléchargements ; les précédents sont effacés.
    pub fn new(
        feed: impl Into<String>,
        current: Version,
        package: Package,
        folder: PathBuf,
    ) -> Self {
        Self {
            feed: feed.into(),
            current,
            package,
            folder,
        }
    }

    /// La version à proposer, s'il y en a une plus récente pour ce paquet.
    pub fn latest(&self) -> Result<Option<Update>> {
        let release = agent()
            .get(&self.feed)
            .header("Accept", "application/vnd.github+json")
            .call()?
            .body_mut()
            .read_to_string()?;
        self.newer(&release)
    }

    fn newer(&self, release: &str) -> Result<Option<Update>> {
        let release: Release = serde_json::from_str(release)?;
        let tag = release.tag_name.trim_start_matches('v');
        let version = Version::parse(tag).with_context(|| format!("étiquette {tag:?}"))?;
        if version <= self.current {
            return Ok(None);
        }
        // Une version peut sortir sans le paquet de ce système.
        let asset = release
            .assets
            .into_iter()
            .find(|asset| asset.name.ends_with(self.package.suffix()));
        let Some(asset) = asset else { return Ok(None) };
        let sha256 = asset
            .digest
            .as_deref()
            .and_then(|digest| digest.strip_prefix("sha256:"))
            .with_context(|| format!("{} n'a pas d'empreinte", asset.name))?
            .to_owned();
        Ok(Some(Update {
            version,
            notes: Notes::of_release(&release.body.unwrap_or_default()),
            name: asset.name,
            url: asset.browser_download_url,
            size: asset.size,
            sha256,
        }))
    }

    /// Télécharge le paquet et vérifie son empreinte. `progress` reçoit chaque
    /// nouveau pourcentage.
    pub fn download(&self, update: &Update, mut progress: impl FnMut(u8)) -> Result<PathBuf> {
        _ = fs::remove_dir_all(&self.folder);
        // Un dossier neuf : Windows garde le fichier d'un installateur encore
        // ouvert, qu'on ne peut alors ni effacer ni réécrire.
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let folder = self.folder.join(now.to_string());
        fs::create_dir_all(&folder)?;
        let name = Path::new(&update.name).file_name().context("nom vide")?;
        let path = folder.join(name);

        let mut response = agent().get(&update.url).call()?;
        // Un octet de trop suffit à refuser un fichier plus long que prévu.
        let mut body = response.body_mut().as_reader().take(update.size + 1);
        let mut file = File::create(&path)?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0; 64 * 1024];
        let (mut received, mut shown) = (0, 0);
        loop {
            let count = body.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            file.write_all(&buffer[..count])?;
            hasher.update(&buffer[..count]);
            received += count as u64;
            let percent = (received * 100 / update.size.max(1)).min(100) as u8;
            if percent != shown {
                shown = percent;
                progress(percent);
            }
        }
        let sha256: String = hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        ensure!(
            received == update.size && sha256.eq_ignore_ascii_case(&update.sha256),
            "{} est incomplet ou modifié",
            update.name
        );
        Ok(path)
    }

    /// Remplace la copie installée par le paquet téléchargé.
    pub fn install(&self, file: &Path) -> Result<Installed> {
        let installed = self.package.install(file)?;
        // L'installateur Windows s'exécute encore depuis ce dossier.
        if let Installed::Relaunch(_) = installed {
            _ = fs::remove_dir_all(&self.folder);
        }
        Ok(installed)
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    body: Option<String>,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
    browser_download_url: String,
}

fn agent() -> Agent {
    let tls = TlsConfig::builder()
        // Ceux du système : ils comptent le certificat d'un réseau d'entreprise.
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
        .build();
    let patience = Some(Duration::from_secs(30));
    Agent::config_builder()
        .tls_config(tls)
        .user_agent(concat!("ColorSteps/", env!("CARGO_PKG_VERSION")))
        .timeout_connect(patience)
        .timeout_recv_response(patience)
        .timeout_per_read(patience)
        .build()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELEASE: &str = r#"{"tag_name": "v1.10.0", "body": "…", "assets": [
        {"name": "ColorSteps-portable.exe", "size": 1, "digest": "sha256:aa", "browser_download_url": "p"},
        {"name": "colorsteps_1.10.0_x64-setup.exe", "size": 2, "digest": "sha256:bb", "browser_download_url": "s"},
        {"name": "colorsteps_1.10.0_amd64.deb", "size": 3, "digest": null, "browser_download_url": "d"}
    ]}"#;

    fn updates(current: &str, package: Package) -> Updates {
        Updates::new("", current.parse().unwrap(), package, PathBuf::new())
    }

    #[test]
    fn only_a_newer_version_is_offered() {
        let offered = |current| updates(current, Package::Setup).newer(RELEASE).unwrap();
        // 1.10 vient après 1.9, ce qu'une comparaison de textes ne voit pas.
        let update = offered("1.9.0").unwrap();
        assert_eq!(update.version, Version::new(1, 10, 0));
        assert_eq!((&*update.url, &*update.sha256), ("s", "bb"));
        assert!(offered("1.10.0").is_none());
        assert!(offered("2.0.0").is_none());
    }

    #[test]
    fn a_release_without_our_package_is_ignored() {
        let mac = updates("1.0.0", Package::App("/Applications/ColorSteps.app".into()));
        assert!(mac.newer(RELEASE).unwrap().is_none());
    }

    #[test]
    fn a_file_without_a_digest_is_refused() {
        let deb = updates("1.0.0", Package::Deb("/usr/bin/colorsteps".into()));
        assert!(deb.newer(RELEASE).is_err());
        assert!(deb.newer("{}").is_err());
    }
}

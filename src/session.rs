//! Ce que l'application retrouve à la prochaine ouverture.

use crate::{color::Format, library::Id, palette::Palette, swatches::Swatches};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub palette: Palette,
    /// Le dégradé ouvert parmi ceux enregistrés.
    pub gradient: Option<Id>,
    pub swatches: Swatches,
    /// La palette ouverte parmi celles enregistrées.
    pub swatches_id: Option<Id>,
    pub format: Format,
    pub panel_open: bool,
    /// La version de l'application qui a écrit ce fichier.
    pub version: Option<Version>,
    /// Celle dont on a lu les nouveautés en la téléchargeant.
    pub news_read: Option<Version>,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            palette: Palette::default(),
            gradient: None,
            swatches: Swatches::default(),
            swatches_id: None,
            format: Format::default(),
            panel_open: true,
            version: None,
            news_read: None,
        }
    }
}

impl Session {
    /// Fichier de session dans le dossier de configuration de l'utilisateur.
    pub fn default_path() -> Option<PathBuf> {
        Some(dirs::config_dir()?.join("ColorSteps").join("session.json"))
    }

    /// Lit la session. Un fichier absent ou illisible donne les réglages par
    /// défaut : il ne doit jamais empêcher l'application de s'ouvrir.
    pub fn load(path: &Path) -> Self {
        let mut session: Session = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        session.palette.sanitize();
        session.swatches.sanitize();
        session
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        write(path, self)
    }
}

/// Écrit à côté puis renomme : une coupure ne laisse pas de fichier tronqué.
pub(crate) fn write(path: &Path, content: &impl Serialize) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let draft = path.with_extension("json.tmp");
    fs::write(&draft, serde_json::to_vec_pretty(content)?)?;
    fs::rename(draft, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{color::Rgb, palette::StepKind};

    /// Dossier temporaire propre à un test, effacé à la fin.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let id = std::process::id();
            Self(std::env::temp_dir().join(format!("colorsteps-{name}-{id}")))
        }

        fn file(&self) -> PathBuf {
            self.0.join("nested").join("session.json")
        }

        fn load(&self, text: &str) -> Session {
            fs::create_dir_all(self.file().parent().unwrap()).unwrap();
            fs::write(self.file(), text).unwrap();
            Session::load(&self.file())
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_session_round_trips() {
        let folder = Folder::new("round-trip");
        let mut session = Session {
            format: Format::Oklch,
            panel_open: false,
            ..Session::default()
        };
        session.palette.set_step_color(4, Rgb::new(255, 0, 0));
        session.save(&folder.file()).unwrap();
        session.save(&folder.file()).unwrap();
        assert_eq!(Session::load(&folder.file()), session);
        let files = fs::read_dir(folder.file().parent().unwrap()).unwrap();
        assert_eq!(files.count(), 1, "le brouillon ne doit pas rester");
    }

    #[test]
    fn unreadable_files_give_the_defaults() {
        let folder = Folder::new("unreadable");
        assert_eq!(Session::load(&folder.file()), Session::default());
        for text in [
            "",
            "{",
            "null",
            "[]",
            "42",
            "{\"palette\": {\"from\": \"zz\"}}",
            "\u{0}",
        ] {
            assert_eq!(folder.load(text), Session::default(), "{text:?}");
        }
    }

    #[test]
    fn partial_and_newer_files_are_read_for_what_they_hold() {
        let folder = Folder::new("partial");
        let session = folder.load(r##"{"future": 1, "palette": {"from": "#FF0000", "x": []}}"##);
        assert_eq!(session.palette.from, Rgb::new(255, 0, 0));
        assert_eq!(session.palette.steps(), 10);
        assert!(session.panel_open);
    }

    #[test]
    fn values_out_of_range_are_brought_back() {
        let folder = Folder::new("range");
        let session = folder.load(
            r##"{"palette": {"steps": 900, "anchors": [
                {"index": 0, "of": 9, "color": "#FF0000"},
                {"index": 9, "of": 9, "color": "#FF0000"},
                {"index": 5, "of": 0, "color": "#FF0000"},
                {"index": 1, "of": 18446744073709551615, "color": "#FF0000"},
                {"index": 4, "of": 8, "color": "#00FF00"}
            ]}}"##,
        );
        let ramp = session.palette.ramp();
        assert_eq!(ramp.len(), 17);
        let locked = ramp.iter().filter(|step| step.kind == StepKind::Locked);
        assert_eq!(locked.count(), 1);
        assert_eq!(ramp[8].color, Rgb::new(0, 255, 0));
    }
}

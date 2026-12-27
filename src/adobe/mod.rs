//! Le nuancier envoyé dans Illustrator ou Photoshop, sans fichier à importer.
//!
//! Windows et macOS laissent une application en ouvrir une autre et lui faire
//! exécuter un script. Aucun plugin à installer chez Adobe.

use crate::{
    export::Sheet,
    files::{self, File},
};
use anyhow::Context as _;
use std::{fmt::Write as _, fs, path::Path};

#[cfg_attr(target_os = "macos", path = "macos.rs")]
#[cfg_attr(target_os = "windows", path = "windows.rs")]
#[cfg_attr(
    not(any(target_os = "macos", target_os = "windows")),
    path = "absent.rs"
)]
mod system;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    Illustrator,
    Photoshop,
}

/// Pourquoi les couleurs ne sont pas arrivées.
#[derive(Debug)]
pub enum Refusal {
    /// macOS demande l'accord de l'utilisateur, qui l'a refusé.
    Forbidden,
    Other(anyhow::Error),
}

impl<E: Into<anyhow::Error>> From<E> for Refusal {
    fn from(error: E) -> Self {
        Refusal::Other(error.into())
    }
}

impl App {
    pub const ALL: [App; 2] = [App::Illustrator, App::Photoshop];

    pub fn name(self) -> &'static str {
        match self {
            App::Illustrator => "Illustrator",
            App::Photoshop => "Photoshop",
        }
    }

    pub fn is_installed(self) -> bool {
        system::is_installed(self)
    }

    /// Ouvre le logiciel, ou le ramène devant, avec les couleurs en place.
    /// Bloque le temps qu'il démarre.
    pub fn open(self, sheet: &Sheet) -> Result<(), Refusal> {
        let script = match self {
            App::Illustrator => illustrator(sheet),
            App::Photoshop => {
                let folder = std::env::temp_dir().join("ColorSteps");
                // Photoshop donne au groupe le nom du fichier.
                let path = folder
                    .join(File::Adobe.file_name(sheet))
                    .with_extension("aco");
                fs::create_dir_all(&folder)
                    .and_then(|()| fs::write(&path, files::photoshop(sheet)))
                    .with_context(|| path.display().to_string())?;
                photoshop(&path)
            }
        };
        let answer = system::run(self, &script)?;
        match answer.trim().strip_prefix("error: ") {
            Some(problem) => Err(anyhow::anyhow!("{problem}").into()),
            None => Ok(()),
        }
    }
}

fn illustrator(sheet: &Sheet) -> String {
    let named = !sheet.name.is_empty();
    let group = sheet.group();
    let colors: Vec<_> = sheet
        .colors
        .iter()
        .map(|(key, color)| {
            // Le code change à chaque envoi, le nom d'une couleur suivie non.
            let name = if named {
                format!("{group}-{key}")
            } else {
                format!("{key} {}", color.hex())
            };
            format!(
                "[{}, [{}, {}, {}]]",
                quote(&name),
                color.r,
                color.g,
                color.b
            )
        })
        .collect();
    format!(
        "{}colorsteps({}, {named}, [{}]);",
        code(include_str!("illustrator.jsx")),
        quote(&files::library(sheet)),
        colors.join(", ")
    )
}

fn photoshop(path: &Path) -> String {
    // `File` lit une adresse : « % » y annonce un caractère codé.
    let path = path
        .to_string_lossy()
        .replace('\\', "/")
        .replace('%', "%25");
    format!(
        "{}colorsteps({});",
        code(include_str!("photoshop.jsx")),
        quote(&path)
    )
}

/// Le script sans ses commentaires, qui ont des accents.
fn code(source: &str) -> String {
    let lines = source.lines();
    lines
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| [line, "\n"])
        .collect()
}

/// Le texte entre guillemets, sans lettre accentuée : il passe d'une application
/// à l'autre quel que soit leur codage.
fn quote(text: &str) -> String {
    let mut quoted = String::from('"');
    for unit in text.encode_utf16() {
        match u8::try_from(unit) {
            Ok(letter @ b' '..=b'~') if letter != b'"' && letter != b'\\' => {
                quoted.push(letter.into());
            }
            _ => _ = write!(quoted, "\\u{unit:04X}"),
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{color::Rgb, palette::Palette};

    const COLORS: [Rgb; 2] = [
        Rgb { r: 0, g: 0, b: 0 },
        Rgb {
            r: 255,
            g: 51,
            b: 0,
        },
    ];

    fn call(script: &str) -> &str {
        script.lines().last().unwrap()
    }

    #[test]
    fn illustrator_follows_the_colors_of_a_named_sheet_only() {
        let colors = || COLORS.into_iter().map(|color| ("", color));
        assert_eq!(
            call(&illustrator(&Sheet::of_swatches(colors(), "Océan"))),
            r#"colorsteps("ColorSteps - Oc\u00E9an", true, [["ocean-1", [0, 0, 0]], ["ocean-2", [255, 51, 0]]]);"#
        );
        assert_eq!(
            call(&illustrator(&Sheet::of_swatches(colors(), ""))),
            r##"colorsteps("ColorSteps", false, [["1 #000000", [0, 0, 0]], ["2 #FF3300", [255, 51, 0]]]);"##
        );
    }

    #[test]
    fn photoshop_reads_the_path_of_any_folder() {
        assert_eq!(
            call(&photoshop(Path::new(r"C:\Zoé\50 %\a.aco"))),
            r#"colorsteps("C:/Zo\u00E9/50 %25/a.aco");"#
        );
    }

    #[test]
    fn scripts_travel_in_plain_letters() {
        let sheet = Sheet::of_gradient(&Palette::default(), "\"Été\"\\\n🌊");
        assert!(illustrator(&sheet).is_ascii());
        assert!(photoshop(Path::new("/tmp/Été")).is_ascii());
        assert_eq!(quote("\"\\\n🌊"), r#""\u0022\u005C\u000A\uD83C\uDF0A""#);
    }
}

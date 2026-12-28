//! Les nouveautés de chaque version, lues dans les journaux du projet.

use semver::Version;

const ENGLISH: &str = include_str!("../CHANGELOG.md");
const FRENCH: &str = include_str!("../CHANGELOG.fr.md");

/// Sépare les deux langues dans la page d'une version sur GitHub. Écrit par
/// `release.yml`.
const FRENCH_TITLE: &str = "# Français";

/// La première version de l'application actuelle : ce qui précède concerne ceux
/// qui la programment.
const FIRST: Version = Version::new(1, 0, 0);

/// Le même texte Markdown dans les deux langues.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Notes {
    pub english: String,
    pub french: String,
}

impl Notes {
    /// Lit la page d'une version. Les plus anciennes sont en anglais seulement.
    pub fn of_release(body: &str) -> Self {
        let body = body.replace("\r\n", "\n");
        let (english, french) = body
            .split_once(&format!("\n{FRENCH_TITLE}\n"))
            .unwrap_or((&body, &body));
        Self {
            english: unwrap_lines(english),
            french: unwrap_lines(french),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.english.is_empty() || self.french.is_empty()
    }
}

/// La version de cette copie.
pub fn current() -> Version {
    env!("CARGO_PKG_VERSION")
        .parse()
        .expect("Cargo vérifie ce numéro")
}

/// Toutes les versions jusqu'à celle-ci, la plus récente d'abord.
pub fn history() -> Vec<(Version, Notes)> {
    let mut french = entries(FRENCH);
    entries(ENGLISH)
        .into_iter()
        .filter(|(version, _)| (FIRST..=current()).contains(version))
        .map(|(version, english)| {
            let french = french
                .iter()
                .position(|(other, _)| *other == version)
                .map_or_else(|| english.clone(), |index| french.swap_remove(index).1);
            (version, Notes { english, french })
        })
        .collect()
}

/// Les sections `## [1.2.3]`. Celle des changements à venir n'en est pas une.
fn entries(changelog: &str) -> Vec<(Version, String)> {
    changelog
        .split("\n## [")
        .skip(1)
        .filter_map(|section| {
            let (title, notes) = section.split_once('\n')?;
            let version = title.split(']').next()?.parse().ok()?;
            Some((version, unwrap_lines(notes)))
        })
        .collect()
}

/// Remet sur une ligne les phrases coupées pour tenir dans le fichier.
fn unwrap_lines(text: &str) -> String {
    let mut unwrapped = String::new();
    for line in text.trim().lines().map(str::trim) {
        let starts = line.is_empty() || line.starts_with(['#', '-', '*']);
        if !unwrapped.is_empty() {
            let follows = !starts && !unwrapped.ends_with('\n');
            unwrapped.push(if follows { ' ' } else { '\n' });
        }
        unwrapped.push_str(line);
    }
    unwrapped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_languages_tell_the_same_versions() {
        let shape = |text| {
            entries(text)
                .into_iter()
                .filter(|(version, _)| *version >= FIRST)
                .map(|(version, notes)| {
                    let count = |start| notes.lines().filter(|l| l.starts_with(start)).count();
                    (version, count("### "), count("- "))
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(shape(ENGLISH), shape(FRENCH));
        let history = history();
        assert_eq!(history[0].0, current(), "cette version a ses nouveautés");
        assert_eq!(history.last().unwrap().0, FIRST);
        assert!(history.iter().all(|(_, notes)| !notes.is_empty()));
    }

    #[test]
    fn a_section_stops_at_the_next_and_loses_its_line_breaks() {
        let text = "# C\n\n## [Unreleased]\n- x\n\n## [1.10.0] - 2026\n\nIntro\nlongue\n\n### Added\n- a\n  b `c`\n- d\n\n## [1.9.0]\n- e\n";
        assert_eq!(
            entries(text),
            [
                (
                    Version::new(1, 10, 0),
                    "Intro longue\n\n### Added\n- a b `c`\n- d".into()
                ),
                (Version::new(1, 9, 0), "- e".into()),
            ]
        );
    }

    #[test]
    fn a_release_page_gives_each_language_its_part() {
        let notes =
            Notes::of_release("### Added\r\n- a\r\n\r\n# Français\r\n\r\n### Ajouts\r\n- b");
        assert_eq!(notes.english, "### Added\n- a");
        assert_eq!(notes.french, "### Ajouts\n- b");
        assert_eq!(Notes::of_release("- a").french, "- a");
        assert!(Notes::of_release("").is_empty());
    }
}

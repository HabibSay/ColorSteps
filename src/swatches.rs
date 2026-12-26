//! Une palette de couleurs réunies une à une, venues de plusieurs dégradés.

use crate::{color::Rgb, library::clean};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Swatch {
    pub color: Rgb,
    /// Vide tant que l'utilisateur n'en donne pas.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

/// Chaque couleur n'y est qu'une fois.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Swatches(Vec<Swatch>);

impl Swatches {
    pub fn all(&self) -> &[Swatch] {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn colors(&self) -> Vec<Rgb> {
        self.0.iter().map(|swatch| swatch.color).collect()
    }

    pub fn place(&self, color: Rgb) -> Option<usize> {
        self.0.iter().position(|swatch| swatch.color == color)
    }

    /// Ajoute la couleur à la fin, ou la retire si elle y est déjà.
    pub fn toggle(&mut self, color: Rgb) {
        if let Some(place) = self.place(color) {
            self.0.remove(place);
        } else {
            self.0.push(Swatch {
                color,
                name: String::new(),
            });
        }
    }

    pub fn rename(&mut self, color: Rgb, name: &str) {
        if let Some(place) = self.place(color) {
            self.0[place].name = clean(name);
        }
    }

    /// Met une couleur à la place voulue ; les autres se décalent.
    pub fn shift(&mut self, color: Rgb, to: usize) {
        if let Some(place) = self.place(color).filter(|_| to < self.0.len()) {
            let swatch = self.0.remove(place);
            self.0.insert(to, swatch);
        }
    }

    /// Ramène une palette lue sur le disque à ce que l'application permet.
    pub fn sanitize(&mut self) {
        for swatch in std::mem::take(&mut self.0) {
            if self.place(swatch.color).is_none() {
                self.0.push(Swatch {
                    name: clean(&swatch.name),
                    ..swatch
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgb = Rgb::new(255, 0, 0);
    const GREEN: Rgb = Rgb::new(0, 255, 0);
    const BLUE: Rgb = Rgb::new(0, 0, 255);

    fn three() -> Swatches {
        let mut swatches = Swatches::default();
        for color in [RED, GREEN, BLUE] {
            swatches.toggle(color);
        }
        swatches
    }

    #[test]
    fn a_color_is_added_once_and_removed_the_same_way() {
        let mut swatches = three();
        assert_eq!(swatches.colors(), [RED, GREEN, BLUE]);
        swatches.toggle(GREEN);
        assert_eq!(swatches.colors(), [RED, BLUE]);
        swatches.toggle(GREEN);
        assert_eq!(swatches.colors(), [RED, BLUE, GREEN]);
    }

    #[test]
    fn colors_move_with_their_name() {
        let mut swatches = three();
        swatches.rename(RED, " fond  clair\n");
        swatches.shift(RED, 2);
        assert_eq!(swatches.colors(), [GREEN, BLUE, RED]);
        assert_eq!(swatches.all()[2].name, "fond clair");
        swatches.shift(RED, 1);
        assert_eq!(swatches.colors(), [GREEN, RED, BLUE]);
        swatches.shift(RED, 3);
        swatches.shift(Rgb::BLACK, 0);
        swatches.rename(Rgb::BLACK, "rien");
        assert_eq!(swatches.colors(), [GREEN, RED, BLUE]);
    }

    #[test]
    fn a_file_edited_by_hand_is_tidied() {
        let text =
            r##"[{"color":"#FF0000","name":" a "},{"color":"#ff0000"},{"color":"#00FF00"}]"##;
        let mut swatches: Swatches = serde_json::from_str(text).unwrap();
        swatches.sanitize();
        assert_eq!(swatches.colors(), [RED, GREEN]);
        assert_eq!(swatches.all()[0].name, "a");
    }
}

//! Couleurs sRGB 8 bits : lecture, écriture et contraste.

mod harmony;
mod mix;
mod space;

pub use harmony::Harmony;
pub use mix::{Easing, Mode, mix};
pub use space::Hsv;

use serde::{Deserialize, Serialize};
use space::{Hsl, Oklch, linear};

/// Une couleur sRGB opaque.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Rgb = Rgb::new(0, 0, 0);
    pub const WHITE: Rgb = Rgb::new(255, 255, 255);

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Construit une couleur depuis `0xRRGGBB`.
    pub const fn from_u32(hex: u32) -> Self {
        Self::new((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
    }

    pub const fn to_u32(self) -> u32 {
        (self.r as u32) << 16 | (self.g as u32) << 8 | self.b as u32
    }

    /// Construit une couleur depuis trois canaux entre 0 et 1, bornés.
    pub fn from_unit(r: f64, g: f64, b: f64) -> Self {
        let channel = |v: f64| (v.clamp(0., 1.) * 255.).round() as u8;
        Self::new(channel(r), channel(g), channel(b))
    }

    /// `#RRGGBB` en majuscules.
    pub fn hex(self) -> String {
        format!("#{:06X}", self.to_u32())
    }

    pub fn random() -> Self {
        use std::hash::{BuildHasher, RandomState};
        // Chaque `RandomState` reçoit une graine différente fournie par l'OS :
        // assez pour tirer une couleur, sans dépendance supplémentaire.
        Self::from_u32(RandomState::new().hash_one(0u8) as u32 & 0xFF_FFFF)
    }

    /// Luminance relative WCAG 2.
    fn luminance(self) -> f64 {
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }
}

impl From<[u8; 3]> for Rgb {
    fn from([r, g, b]: [u8; 3]) -> Self {
        Self::new(r, g, b)
    }
}

/// Une couleur s'enregistre sous la forme `#RRGGBB`.
impl Serialize for Rgb {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.hex())
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        parse(&text).ok_or_else(|| serde::de::Error::custom("couleur illisible"))
    }
}

/// Lit n'importe quelle couleur CSS (hex avec ou sans `#`, `rgb()`, `hsl()`,
/// `oklch()`, nom…). L'opacité est ignorée, sauf si la couleur est invisible.
pub fn parse(text: &str) -> Option<Rgb> {
    let color = csscolorparser::parse(text.trim()).ok()?;
    (color.a > 0.).then(|| Rgb::from_unit(color.r.into(), color.g.into(), color.b.into()))
}

/// Format d'écriture d'une couleur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    #[default]
    Hex,
    Rgb,
    Hsl,
    Oklch,
}

impl Format {
    pub const ALL: [Format; 4] = [Format::Hex, Format::Rgb, Format::Hsl, Format::Oklch];

    pub fn label(self) -> &'static str {
        match self {
            Format::Hex => "HEX",
            Format::Rgb => "RGB",
            Format::Hsl => "HSL",
            Format::Oklch => "OKLCH",
        }
    }

    pub fn write(self, color: Rgb) -> String {
        match self {
            Format::Hex => color.hex(),
            Format::Rgb => format!("rgb({}, {}, {})", color.r, color.g, color.b),
            Format::Hsl => {
                let Hsl { h, s, l } = Hsl::from(color);
                let (h, s, l) = (h.round() % 360., (s * 100.).round(), (l * 100.).round());
                format!("hsl({h}, {s}%, {l}%)")
            }
            Format::Oklch => {
                let Oklch { l, c, h } = Oklch::from(color);
                // Une teinte sans chroma n'a pas de sens : on écrit 0.
                let h = if c < 0.00005 { 0. } else { h };
                let (l, c, h) = (trim(l * 100., 2), trim(c, 4), trim(h, 2));
                format!("oklch({l}% {c} {h})")
            }
        }
    }
}

/// Écrit un nombre avec au plus `digits` décimales, sans zéros inutiles.
fn trim(value: f64, digits: usize) -> String {
    let text = format!("{value:.digits$}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// Rapport de contraste WCAG 2, entre 1 et 21.
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (a.luminance(), b.luminance());
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Couleur de texte la plus lisible sur `background` : noir ou blanc.
///
/// L'une des deux atteint toujours au moins 4,5:1.
pub fn ink(background: Rgb) -> Rgb {
    if contrast(background, Rgb::BLACK) >= contrast(background, Rgb::WHITE) {
        Rgb::BLACK
    } else {
        Rgb::WHITE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un échantillon régulier de tout l'espace sRGB, extrêmes compris.
    pub(super) fn grid() -> impl Iterator<Item = Rgb> {
        let levels = || (0..=255u8).step_by(15);
        levels()
            .flat_map(move |r| levels().flat_map(move |g| levels().map(move |b| Rgb::new(r, g, b))))
    }

    #[test]
    fn hex_round_trips() {
        assert_eq!(parse("#0EBEFF"), Some(Rgb::new(14, 190, 255)));
        assert_eq!(Rgb::new(14, 190, 255).hex(), "#0EBEFF");
        assert_eq!(Rgb::new(0, 0, 10).hex(), "#00000A");
        assert_eq!(parse("#1A2B3C").unwrap().hex(), "#1A2B3C");
    }

    #[test]
    fn parses_css_colors() {
        let cyan = Some(Rgb::new(14, 190, 255));
        assert_eq!(parse("#0be"), Some(Rgb::new(0, 0xBB, 0xEE)));
        assert_eq!(parse("  0ebeff "), cyan);
        assert_eq!(parse("rgb(14, 190, 255)"), cyan);
        assert_eq!(parse("rgb(14 190 255)"), cyan);
        assert_eq!(parse("rgba(14, 190, 255, 0.5)"), cyan);
        assert_eq!(parse("hsl(0, 100%, 50%)"), Some(Rgb::new(255, 0, 0)));
        assert_eq!(parse("hsl(120, 100%, 50%)"), Some(Rgb::new(0, 255, 0)));
        assert_eq!(parse("Red"), Some(Rgb::new(255, 0, 0)));
    }

    #[test]
    fn rejects_what_is_not_a_visible_color() {
        for text in [
            "",
            " ",
            "#",
            "#zz",
            "#12345",
            "nope",
            "transparent",
            "rgb(1,2",
        ] {
            assert_eq!(parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn writes_every_format() {
        let cyan = Rgb::new(14, 190, 255);
        assert_eq!(Format::Hex.write(cyan), "#0EBEFF");
        assert_eq!(Format::Rgb.write(cyan), "rgb(14, 190, 255)");
        assert_eq!(Format::Hsl.write(cyan), "hsl(196, 100%, 53%)");
        assert_eq!(Format::Oklch.write(Rgb::WHITE), "oklch(100% 0 0)");
        assert_eq!(Format::Oklch.write(Rgb::BLACK), "oklch(0% 0 0)");
        // Une teinte de 359,8° s'arrondit à 0, pas à 360.
        assert_eq!(Format::Hsl.write(Rgb::new(255, 0, 1)), "hsl(0, 100%, 50%)");
    }

    #[test]
    fn oklch_text_reads_back_to_the_same_color() {
        // Écrire plus de décimales rendrait le code illisible pour gagner un
        // écart invisible : un niveau sur 255 est toléré.
        for color in grid() {
            let text = Format::Oklch.write(color);
            let read = parse(&text).unwrap();
            let gaps = [(read.r, color.r), (read.g, color.g), (read.b, color.b)];
            assert!(gaps.iter().all(|(a, b)| a.abs_diff(*b) <= 1), "{text}");
        }
    }

    #[test]
    fn ink_is_always_readable() {
        for color in grid() {
            assert!(contrast(color, ink(color)) >= 4.5, "{}", color.hex());
        }
        // L'ancienne règle posait du blanc à 2,1:1 sur le cyan par défaut.
        assert_eq!(ink(Rgb::new(14, 190, 255)), Rgb::BLACK);
        assert_eq!(ink(Rgb::BLACK), Rgb::WHITE);
        assert_eq!(ink(Rgb::WHITE), Rgb::BLACK);
    }

    #[test]
    fn contrast_matches_wcag_reference_values() {
        assert!((contrast(Rgb::BLACK, Rgb::WHITE) - 21.).abs() < 1e-9);
        assert!((contrast(Rgb::WHITE, Rgb::WHITE) - 1.).abs() < 1e-9);
        // Le gris #767676 est la référence usuelle du seuil AA sur blanc.
        assert!((contrast(Rgb::from_u32(0x767676), Rgb::WHITE) - 4.54).abs() < 0.01);
    }

    #[test]
    fn random_colors_differ() {
        let colors: std::collections::HashSet<_> = (0..50).map(|_| Rgb::random()).collect();
        assert!(colors.len() > 40);
    }

    #[test]
    fn serializes_as_hex() {
        let json = serde_json::to_string(&Rgb::new(14, 190, 255)).unwrap();
        assert_eq!(json, "\"#0EBEFF\"");
        assert_eq!(
            serde_json::from_str::<Rgb>(&json).unwrap(),
            Rgb::new(14, 190, 255)
        );
        assert!(serde_json::from_str::<Rgb>("\"nope\"").is_err());
    }
}

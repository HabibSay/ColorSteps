//! Couleurs partenaires d'une couleur donnée.

use super::{Rgb, space::Hsl};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harmony {
    Complementary,
    Analogous,
    Triadic,
    Monochrome,
}

impl Harmony {
    pub const ALL: [Harmony; 4] = [
        Harmony::Complementary,
        Harmony::Analogous,
        Harmony::Triadic,
        Harmony::Monochrome,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Harmony::Complementary => "Complémentaire",
            Harmony::Analogous => "Analogue",
            Harmony::Triadic => "Triadique",
            Harmony::Monochrome => "Monochrome",
        }
    }

    pub fn of(self, color: Rgb) -> Vec<Rgb> {
        let base = Hsl::from(color);
        let turn = |degrees: f64| {
            Rgb::from(Hsl {
                h: (base.h + degrees).rem_euclid(360.),
                ..base
            })
        };
        let shade = |delta: f64| {
            Rgb::from(Hsl {
                l: (base.l + delta).clamp(0., 1.),
                ..base
            })
        };
        match self {
            Harmony::Complementary => vec![turn(180.)],
            Harmony::Analogous => vec![turn(-30.), turn(30.)],
            Harmony::Triadic => vec![turn(120.), turn(240.)],
            Harmony::Monochrome => vec![shade(-0.2), shade(0.2)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgb = Rgb::new(255, 0, 0);

    #[test]
    fn partners_of_red() {
        let hex = |h: Harmony| h.of(RED).iter().map(|c| c.hex()).collect::<Vec<_>>();
        assert_eq!(hex(Harmony::Complementary), ["#00FFFF"]);
        assert_eq!(hex(Harmony::Triadic), ["#00FF00", "#0000FF"]);
        assert_eq!(hex(Harmony::Analogous), ["#FF0080", "#FF8000"]);
        assert_eq!(hex(Harmony::Monochrome), ["#990000", "#FF6666"]);
    }

    #[test]
    fn monochrome_stays_in_range_at_the_extremes() {
        assert_eq!(Harmony::Monochrome.of(Rgb::BLACK)[0], Rgb::BLACK);
        assert_eq!(Harmony::Monochrome.of(Rgb::WHITE)[1], Rgb::WHITE);
    }
}

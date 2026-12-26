//! Interpolation entre deux couleurs et courbes de répartition.

use super::{
    Rgb,
    space::{Hsl, Oklab, Oklch},
};
use serde::{Deserialize, Serialize};

/// Espace dans lequel les étapes sont calculées.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Oklab,
    Oklch,
    Hsl,
    Rgb,
}

impl Mode {
    pub const ALL: [Mode; 4] = [Mode::Oklab, Mode::Oklch, Mode::Hsl, Mode::Rgb];

    pub fn label(self) -> &'static str {
        match self {
            Mode::Oklab => "OKLab",
            Mode::Oklch => "OKLCH",
            Mode::Hsl => "HSL",
            Mode::Rgb => "RVB",
        }
    }

    /// Identifiant stable utilisé dans l'export JSON.
    pub fn id(self) -> &'static str {
        match self {
            Mode::Oklab => "oklab",
            Mode::Oklch => "oklch",
            Mode::Hsl => "hsl",
            Mode::Rgb => "rgb",
        }
    }
}

/// Courbe de répartition des étapes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Easing {
    #[default]
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
}

impl Easing {
    pub const ALL: [Easing; 4] = [
        Easing::Linear,
        Easing::EaseIn,
        Easing::EaseOut,
        Easing::EaseInOut,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Easing::Linear => "Linéaire",
            Easing::EaseIn => "Ease-in",
            Easing::EaseOut => "Ease-out",
            Easing::EaseInOut => "Ease-in-out",
        }
    }

    /// Identifiant stable utilisé dans l'export JSON.
    pub fn id(self) -> &'static str {
        match self {
            Easing::Linear => "linear",
            Easing::EaseIn => "ease-in",
            Easing::EaseOut => "ease-out",
            Easing::EaseInOut => "ease-in-out",
        }
    }

    /// Valeur de la courbe en `t`, entre 0 et 1. Strictement croissante.
    pub fn at(self, t: f64) -> f64 {
        match self {
            Easing::Linear => t,
            Easing::EaseIn => t.powi(3),
            Easing::EaseOut => 1. - (1. - t).powi(3),
            Easing::EaseInOut if t < 0.5 => 4. * t.powi(3),
            Easing::EaseInOut => 1. - (2. - 2. * t).powi(3) / 2.,
        }
    }
}

/// Couleur à la fraction `t` du chemin entre `from` et `to`.
pub fn mix(mode: Mode, from: Rgb, to: Rgb, t: f64) -> Rgb {
    if t <= 0. {
        return from;
    }
    if t >= 1. {
        return to;
    }
    let lerp = |a: f64, b: f64| a + (b - a) * t;
    match mode {
        Mode::Rgb => {
            let channel = |a: u8, b: u8| lerp(a.into(), b.into()).round() as u8;
            Rgb::new(
                channel(from.r, to.r),
                channel(from.g, to.g),
                channel(from.b, to.b),
            )
        }
        Mode::Oklab => {
            let (a, b) = (Oklab::from(from), Oklab::from(to));
            Oklab {
                l: lerp(a.l, b.l),
                a: lerp(a.a, b.a),
                b: lerp(a.b, b.b),
            }
            .into()
        }
        Mode::Oklch => {
            let (a, b) = (Oklch::from(from), Oklch::from(to));
            Oklch {
                l: lerp(a.l, b.l),
                c: lerp(a.c, b.c),
                // Le calcul laisse aux gris une chroma infime mais non nulle.
                h: hue(a.h, a.c < 0.002, b.h, b.c < 0.002, t),
            }
            .into()
        }
        Mode::Hsl => {
            let (a, b) = (Hsl::from(from), Hsl::from(to));
            Hsl {
                h: hue(a.h, a.s == 0., b.h, b.s == 0., t),
                s: lerp(a.s, b.s),
                l: lerp(a.l, b.l),
            }
            .into()
        }
    }
}

/// Interpole deux teintes par le plus court chemin. Un gris n'a pas de teinte :
/// il emprunte celle de l'autre couleur au lieu de tirer vers le rouge (0°).
fn hue(a: f64, a_is_gray: bool, b: f64, b_is_gray: bool, t: f64) -> f64 {
    match (a_is_gray, b_is_gray) {
        (true, _) => b,
        (_, true) => a,
        _ => {
            let delta = (b - a + 180.).rem_euclid(360.) - 180.;
            (a + delta * t).rem_euclid(360.)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgb = Rgb::new(255, 0, 0);
    const GRAY: Rgb = Rgb::new(128, 128, 128);

    #[test]
    fn endpoints_are_exact_in_every_mode() {
        let (from, to) = (Rgb::from_u32(0x0EBEFF), Rgb::from_u32(0xFF42B3));
        for mode in Mode::ALL {
            assert_eq!(mix(mode, from, to, 0.), from);
            assert_eq!(mix(mode, from, to, 1.), to);
        }
    }

    #[test]
    fn rgb_midpoint_is_linear_and_oklab_is_not() {
        let mid = |mode| mix(mode, Rgb::BLACK, Rgb::WHITE, 0.5);
        assert_eq!(mid(Mode::Rgb), GRAY);
        assert_eq!(mid(Mode::Oklab), Rgb::new(99, 99, 99));
    }

    #[test]
    fn hue_takes_the_short_way_around() {
        // De 350° à 10° en passant par 0°, pas par 180°.
        let from = Rgb::from(Hsl {
            h: 350.,
            s: 1.,
            l: 0.5,
        });
        let to = Rgb::from(Hsl {
            h: 10.,
            s: 1.,
            l: 0.5,
        });
        assert_eq!(mix(Mode::Hsl, from, to, 0.5), RED);
        assert_eq!(mix(Mode::Hsl, to, from, 0.5), RED);
    }

    #[test]
    fn gray_borrows_the_hue_of_the_other_color() {
        let blue = Rgb::new(0, 0, 255);
        for mode in [Mode::Hsl, Mode::Oklch] {
            for (from, to) in [(GRAY, blue), (blue, GRAY), (Rgb::WHITE, blue)] {
                for step in 1..10 {
                    let c = mix(mode, from, to, f64::from(step) / 10.);
                    assert!(c.b >= c.r && c.b >= c.g, "{mode:?} {}", c.hex());
                }
            }
        }
        assert_eq!(mix(Mode::Hsl, Rgb::BLACK, Rgb::WHITE, 0.5), GRAY);
    }

    #[test]
    fn curves_keep_their_ends_and_always_rise() {
        for easing in Easing::ALL {
            assert!(easing.at(0.).abs() < 1e-12);
            assert!((easing.at(1.) - 1.).abs() < 1e-12);
            for i in 0..100 {
                let t = f64::from(i) / 100.;
                assert!(easing.at(t + 0.01) > easing.at(t), "{easing:?} {t}");
            }
        }
        assert!(Easing::EaseIn.at(0.5) < 0.5);
        assert!(Easing::EaseOut.at(0.5) > 0.5);
        assert!((Easing::EaseInOut.at(0.5) - 0.5).abs() < 1e-12);
    }
}

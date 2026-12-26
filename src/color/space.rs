//! Conversions entre sRGB, HSL, OKLab et OKLCH.

use super::Rgb;

/// Canal sRGB 8 bits vers lumière linéaire.
pub fn linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn gamma(c: f64) -> f64 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1. / 2.4) - 0.055
    }
}

/// Teinte en degrés, saturation et clarté entre 0 et 1.
#[derive(Clone, Copy, Debug)]
pub struct Hsl {
    pub h: f64,
    pub s: f64,
    pub l: f64,
}

impl From<Rgb> for Hsl {
    fn from(color: Rgb) -> Self {
        let [r, g, b] = [color.r, color.g, color.b].map(|c| f64::from(c) / 255.);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let (l, d) = ((max + min) / 2., max - min);
        if d == 0. {
            return Hsl { h: 0., s: 0., l };
        }
        let h = if max == r {
            ((g - b) / d).rem_euclid(6.)
        } else if max == g {
            (b - r) / d + 2.
        } else {
            (r - g) / d + 4.
        };
        Hsl {
            h: h * 60.,
            s: d / (1. - (2. * l - 1.).abs()),
            l,
        }
    }
}

impl From<Hsl> for Rgb {
    fn from(Hsl { h, s, l }: Hsl) -> Self {
        let channel = |n: f64| {
            let k = (n + h / 30.).rem_euclid(12.);
            l - s * l.min(1. - l) * (k - 3.).min(9. - k).clamp(-1., 1.)
        };
        Rgb::from_unit(channel(0.), channel(8.), channel(4.))
    }
}

/// Teinte en degrés, saturation et valeur entre 0 et 1 : les axes du nuancier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsv {
    pub h: f64,
    pub s: f64,
    pub v: f64,
}

impl Hsv {
    /// Position d'une couleur dans le nuancier. Un gris n'a pas de teinte et
    /// le noir pas de saturation : on garde alors celles d'`before`, pour que
    /// le curseur ne saute pas pendant un glissement.
    pub fn following(color: Rgb, before: Hsv) -> Self {
        let [r, g, b] = [color.r, color.g, color.b].map(|c| f64::from(c) / 255.);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let h = if max == min {
            before.h
        } else {
            Hsl::from(color).h
        };
        let s = if max == 0. {
            before.s
        } else {
            (max - min) / max
        };
        Self { h, s, v: max }
    }
}

impl From<Hsv> for Rgb {
    fn from(Hsv { h, s, v }: Hsv) -> Self {
        let channel = |n: f64| {
            let k = (n + h / 60.).rem_euclid(6.);
            v - v * s * k.min(4. - k).clamp(0., 1.)
        };
        Rgb::from_unit(channel(5.), channel(3.), channel(1.))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Oklab {
    pub l: f64,
    pub a: f64,
    pub b: f64,
}

impl Oklab {
    /// Canaux sRGB non bornés : hors de 0..1, la couleur n'est pas affichable.
    fn to_unit(self) -> [f64; 3] {
        let Oklab { l, a, b } = self;
        let l_ = (l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
        let m_ = (l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
        let s_ = (l - 0.089_484_177_5 * a - 1.291_485_548_0 * b).powi(3);
        [
            4.076_741_662_1 * l_ - 3.307_711_591_3 * m_ + 0.230_969_929_2 * s_,
            -1.268_438_004_6 * l_ + 2.609_757_401_1 * m_ - 0.341_319_396_5 * s_,
            -0.004_196_086_3 * l_ - 0.703_418_614_7 * m_ + 1.707_614_701_0 * s_,
        ]
        .map(gamma)
    }
}

impl From<Rgb> for Oklab {
    fn from(color: Rgb) -> Self {
        let [r, g, b] = [color.r, color.g, color.b].map(linear);
        let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
        let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
        let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
        Oklab {
            l: 0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
            a: 1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
            b: 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
        }
    }
}

impl From<Oklab> for Rgb {
    fn from(color: Oklab) -> Self {
        let [r, g, b] = color.to_unit();
        Rgb::from_unit(r, g, b)
    }
}

/// Clarté entre 0 et 1, chroma, teinte en degrés.
#[derive(Clone, Copy, Debug)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

impl From<Rgb> for Oklch {
    fn from(color: Rgb) -> Self {
        let Oklab { l, a, b } = color.into();
        Oklch {
            l,
            c: a.hypot(b),
            h: b.atan2(a).to_degrees().rem_euclid(360.),
        }
    }
}

impl From<Oklch> for Oklab {
    fn from(Oklch { l, c, h }: Oklch) -> Self {
        let (sin, cos) = h.to_radians().sin_cos();
        Oklab {
            l,
            a: c * cos,
            b: c * sin,
        }
    }
}

impl From<Oklch> for Rgb {
    /// Réduit la chroma jusqu'à une couleur affichable, à clarté et teinte
    /// constantes. Borner chaque canal ferait dériver la teinte.
    fn from(color: Oklch) -> Self {
        let displayable = |c: f64| {
            let unit = Oklab::from(Oklch { c, ..color }).to_unit();
            unit.iter().all(|v| (-0.001..=1.001).contains(v))
        };
        let mut c = color.c;
        if !displayable(c) {
            let (mut low, mut high) = (0., c);
            for _ in 0..24 {
                c = (low + high) / 2.;
                if displayable(c) { low = c } else { high = c }
            }
            c = low;
        }
        Oklab::from(Oklch { c, ..color }).into()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::grid;
    use super::*;

    #[test]
    fn every_space_round_trips() {
        for color in grid() {
            assert_eq!(Rgb::from(Hsl::from(color)), color, "hsl {}", color.hex());
            assert_eq!(
                Rgb::from(Oklab::from(color)),
                color,
                "oklab {}",
                color.hex()
            );
            assert_eq!(
                Rgb::from(Oklch::from(color)),
                color,
                "oklch {}",
                color.hex()
            );
        }
    }

    #[test]
    fn hsv_round_trips_and_keeps_what_grey_and_black_lack() {
        let before = Hsv {
            h: 210.,
            s: 0.4,
            v: 1.,
        };
        for color in grid() {
            let hsv = Hsv::following(color, before);
            assert_eq!(Rgb::from(hsv), color, "{}", color.hex());
        }
        let grey = Hsv::following(Rgb::new(90, 90, 90), before);
        assert_eq!((grey.h, grey.s), (210., 0.));
        let black = Hsv::following(Rgb::BLACK, before);
        assert_eq!(black, Hsv { v: 0., ..before });
    }

    #[test]
    fn matches_published_oklch_of_red() {
        let red = Oklch::from(Rgb::new(255, 0, 0));
        assert!((red.l - 0.628).abs() < 0.001);
        assert!((red.c - 0.258).abs() < 0.001);
        assert!((red.h - 29.23).abs() < 0.02);
    }

    #[test]
    fn undisplayable_oklch_keeps_its_hue() {
        let vivid = Oklch {
            l: 0.7,
            c: 0.4,
            h: 150.,
        };
        let shown = Oklch::from(Rgb::from(vivid));
        assert!((shown.h - 150.).abs() < 1.5, "{shown:?}");
        assert!((shown.l - 0.7).abs() < 0.01, "{shown:?}");
    }
}

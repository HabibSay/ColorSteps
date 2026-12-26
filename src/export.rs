//! Écriture de la palette en code ou en image.

use crate::{
    color::{Format, Rgb},
    palette::Palette,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Export {
    #[default]
    Css,
    Variables,
    Tailwind4,
    Tailwind3,
    Scss,
    Json,
    Svg,
}

impl Export {
    pub const ALL: [Export; 7] = [
        Export::Css,
        Export::Variables,
        Export::Tailwind4,
        Export::Tailwind3,
        Export::Scss,
        Export::Json,
        Export::Svg,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Export::Css => "CSS",
            Export::Variables => "Variables",
            Export::Tailwind4 => "Tailwind 4",
            Export::Tailwind3 => "Tailwind 3",
            Export::Scss => "SCSS",
            Export::Json => "JSON",
            Export::Svg => "SVG",
        }
    }

    /// `name` distingue plusieurs dégradés dans un même projet ; il peut être
    /// vide. Le JSON et le SVG gardent l'hexadécimal, lisible par tous les
    /// outils.
    pub fn write(self, palette: &Palette, format: Format, name: &str) -> String {
        let colors = palette.colors();
        let slug = slug(name);
        let or = |default| slug.as_deref().unwrap_or(default);
        let code = |color: &Rgb| format.write(*color);
        // Une ligne par étape, numérotée à partir de 1.
        let lines = |line: &dyn Fn(usize, &Rgb) -> String| {
            let lines: Vec<_> = colors.iter().zip(1..).map(|(c, n)| line(n, c)).collect();
            lines.join("\n")
        };
        match self {
            Export::Css => {
                let stops: Vec<_> = colors.iter().map(code).collect();
                format!("background: linear-gradient(90deg, {});", stops.join(", "))
            }
            Export::Variables => format!(
                ":root {{\n{}\n}}",
                lines(&|n, c| format!("  --{}-{n}: {};", or("step"), code(c)))
            ),
            Export::Tailwind4 => {
                // Tailwind 4 ignore les classes écrites dans un autre alphabet.
                let name = slug.as_deref().filter(|slug| slug.is_ascii());
                let name = name.unwrap_or("gradient");
                format!(
                    "@theme {{\n{}\n}}",
                    lines(&|n, c| format!("  --color-{name}-{n}: {};", code(c)))
                )
            }
            Export::Tailwind3 => format!(
                "// tailwind.config.js\nmodule.exports = {{\n  theme: {{\n    extend: {{\n      \
                 colors: {{\n        {}: {{\n{}\n        }}\n      }}\n    }}\n  }}\n}}",
                match or("gradient") {
                    key if key.contains('-') => format!("'{key}'"),
                    key => key.to_owned(),
                },
                lines(&|n, c| format!("          '{n}': '{}',", code(c)))
            ),
            Export::Scss => format!(
                "{}\n\n${}: (\n{}\n);",
                lines(&|n, c| format!("${}-{n}: {};", or("step"), code(c))),
                // Sans « -steps », « Océan 2 » prendrait la place de l'étape 2
                // d'« Océan ».
                slug.as_ref()
                    .map_or("steps".to_owned(), |slug| format!("{slug}-steps")),
                lines(&|n, _| format!("  {n}: ${}-{n},", or("step")))
            ),
            Export::Json => {
                let list: Vec<_> = colors
                    .iter()
                    .map(|color| format!("    \"{}\"", color.hex()))
                    .collect();
                let name = match name {
                    "" => String::new(),
                    name => format!("  \"name\": {},\n", serde_json::Value::from(name)),
                };
                format!(
                    "{{\n{name}  \"from\": \"{}\",\n  \"to\": \"{}\",\n  \"mode\": \"{}\",\n  \
                     \"easing\": \"{}\",\n  \"steps\": {},\n  \"colors\": [\n{}\n  ]\n}}",
                    palette.from.hex(),
                    palette.to.hex(),
                    palette.mode.id(),
                    palette.easing.id(),
                    colors.len(),
                    list.join(",\n")
                )
            }
            Export::Svg => {
                let bands: Vec<_> = bands(colors.len(), PNG_WIDTH)
                    .zip(&colors)
                    .map(|((x, width), color)| {
                        let fill = color.hex();
                        format!("  <rect x=\"{x}\" width=\"{width}\" height=\"{PNG_HEIGHT}\" fill=\"{fill}\"/>")
                    })
                    .collect();
                format!(
                    "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {PNG_WIDTH} {PNG_HEIGHT}\" \
                     shape-rendering=\"crispEdges\">\n{}\n</svg>",
                    bands.join("\n")
                )
            }
        }
    }
}

/// Le nom tel qu'on l'écrit dans du code : « Bleu océan » donne `bleu-ocean`.
/// Rien s'il n'en reste aucune lettre.
pub fn slug(name: &str) -> Option<String> {
    let mut slug = String::new();
    for letter in name.chars().flat_map(char::to_lowercase) {
        match letter {
            'à'..='å' | 'ā' | 'ă' | 'ą' => slug.push('a'),
            'ç' | 'ć' | 'č' => slug.push('c'),
            'ď' | 'đ' => slug.push('d'),
            'è'..='ë' | 'ē' | 'ė' | 'ę' | 'ě' => slug.push('e'),
            'ğ' => slug.push('g'),
            'ì'..='ï' | 'ī' | 'ı' => slug.push('i'),
            'ł' => slug.push('l'),
            'ñ' | 'ń' | 'ň' => slug.push('n'),
            'ò'..='ö' | 'ø' | 'ō' | 'ő' => slug.push('o'),
            'ř' => slug.push('r'),
            'ś' | 'ş' | 'ș' | 'š' => slug.push('s'),
            'ţ' | 'ț' | 'ť' => slug.push('t'),
            'ù'..='ü' | 'ū' | 'ů' | 'ű' => slug.push('u'),
            'ý' | 'ÿ' => slug.push('y'),
            'ź' | 'ż' | 'ž' => slug.push('z'),
            'æ' => slug.push_str("ae"),
            'œ' => slug.push_str("oe"),
            'ß' => slug.push_str("ss"),
            // Accents écrits à part de leur lettre.
            '\u{300}'..='\u{36F}' => {}
            letter if letter.is_alphanumeric() => slug.push(letter),
            _ if slug.ends_with('-') => {}
            _ => slug.push('-'),
        }
    }
    let slug = slug.trim_matches('-');
    match slug.chars().next()? {
        // Aucun langage n'accepte partout un nom qui commence par un chiffre.
        first if first.is_numeric() => Some(format!("gradient-{slug}")),
        _ => Some(slug.to_owned()),
    }
}

pub const PNG_WIDTH: u32 = 1200;
pub const PNG_HEIGHT: u32 = 630;

/// Position et largeur de chaque bande, au pixel près et sans trou.
pub fn bands(count: usize, width: u32) -> impl Iterator<Item = (u32, u32)> {
    let edge = move |i: usize| (i as u32 * width) / count as u32;
    (0..count).map(move |i| (edge(i), edge(i + 1) - edge(i)))
}

/// Image PNG 1200 × 630 des bandes de couleur.
pub fn png(colors: &[Rgb]) -> image::ImageResult<Vec<u8>> {
    let mut row = Vec::with_capacity(PNG_WIDTH as usize);
    for ((_, width), color) in bands(colors.len(), PNG_WIDTH).zip(colors) {
        row.extend(std::iter::repeat_n(
            image::Rgb([color.r, color.g, color.b]),
            width as usize,
        ));
    }
    let picture = image::RgbImage::from_fn(PNG_WIDTH, PNG_HEIGHT, |x, _| row[x as usize]);
    let mut bytes = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut bytes, image::ImageFormat::Png)?;
    Ok(bytes.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Mode;

    fn gray() -> Palette {
        let mut palette = Palette::new(Rgb::BLACK, Rgb::WHITE);
        palette.mode = Mode::Rgb;
        palette.set_steps(3);
        palette
    }

    fn write(export: Export) -> String {
        export.write(&gray(), Format::Hex, "")
    }

    #[test]
    fn css_holds_every_stop() {
        assert_eq!(
            write(Export::Css),
            "background: linear-gradient(90deg, #000000, #808080, #FFFFFF);"
        );
        assert_eq!(
            Export::Css.write(&gray(), Format::Rgb, ""),
            "background: linear-gradient(90deg, rgb(0, 0, 0), rgb(128, 128, 128), rgb(255, 255, 255));"
        );
    }

    #[test]
    fn stylesheets_number_the_steps() {
        assert_eq!(
            write(Export::Variables),
            ":root {\n  --step-1: #000000;\n  --step-2: #808080;\n  --step-3: #FFFFFF;\n}"
        );
        assert_eq!(
            write(Export::Tailwind4),
            "@theme {\n  --color-gradient-1: #000000;\n  --color-gradient-2: #808080;\n  \
             --color-gradient-3: #FFFFFF;\n}"
        );
        assert_eq!(
            write(Export::Scss),
            "$step-1: #000000;\n$step-2: #808080;\n$step-3: #FFFFFF;\n\n\
             $steps: (\n  1: $step-1,\n  2: $step-2,\n  3: $step-3,\n);"
        );
    }

    #[test]
    fn tailwind_3_is_a_balanced_config() {
        let config = write(Export::Tailwind3);
        assert!(config.contains("gradient: {\n          '1': '#000000',"));
        assert_eq!(config.matches('{').count(), config.matches('}').count());
    }

    #[test]
    fn json_is_valid_and_carries_the_settings() {
        // Même dans un autre format, le JSON reste en hexadécimal.
        let json = Export::Json.write(&gray(), Format::Oklch, "");
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "from": "#000000", "to": "#FFFFFF", "mode": "rgb", "easing": "linear",
                "steps": 3, "colors": ["#000000", "#808080", "#FFFFFF"],
            })
        );
    }

    #[test]
    fn a_name_replaces_the_usual_ones() {
        let named = |export: Export, name| export.write(&gray(), Format::Hex, name);
        assert_eq!(
            named(Export::Variables, "Océan"),
            ":root {\n  --ocean-1: #000000;\n  --ocean-2: #808080;\n  --ocean-3: #FFFFFF;\n}"
        );
        assert!(named(Export::Tailwind4, "Océan").contains("  --color-ocean-1: #000000;"));
        assert!(named(Export::Tailwind3, "Océan").contains("        ocean: {\n"));
        assert!(named(Export::Tailwind3, "Océan 2").contains("        'ocean-2': {\n"));
        assert_eq!(
            named(Export::Scss, "Océan"),
            "$ocean-1: #000000;\n$ocean-2: #808080;\n$ocean-3: #FFFFFF;\n\n\
             $ocean-steps: (\n  1: $ocean-1,\n  2: $ocean-2,\n  3: $ocean-3,\n);"
        );
        let json: serde_json::Value =
            serde_json::from_str(&named(Export::Json, "L'\"Océan\"")).unwrap();
        assert_eq!(json["name"], "L'\"Océan\"");
        assert_eq!(json["steps"], 3);
        for export in [Export::Css, Export::Svg] {
            assert_eq!(named(export, "Océan"), write(export));
        }
        assert!(named(Export::Variables, "Море").contains("--море-1"));
        assert_eq!(named(Export::Tailwind4, "Море"), write(Export::Tailwind4));
        // Un nom sans aucune lettre ne laisse pas de code cassé.
        assert_eq!(named(Export::Scss, "🌊"), write(Export::Scss));
    }

    #[test]
    fn names_become_valid_code() {
        for (name, expected) in [
            ("Océan", Some("ocean")),
            ("Oce\u{301}an", Some("ocean")),
            ("  Bleu -- d'Été / Nuit !", Some("bleu-d-ete-nuit")),
            ("Œuf Çà ÿ Łódź", Some("oeuf-ca-y-lodz")),
            ("2024", Some("gradient-2024")),
            ("Море", Some("море")),
            ("a\"; } b", Some("a-b")),
            ("", None),
            ("🌊 !", None),
        ] {
            assert_eq!(slug(name).as_deref(), expected, "{name:?}");
        }
    }

    #[test]
    fn svg_covers_the_whole_width() {
        let svg = write(Export::Svg);
        assert_eq!(svg.matches("<rect").count(), 3);
        assert!(svg.contains("<rect x=\"800\" width=\"400\" height=\"630\" fill=\"#FFFFFF\"/>"));
    }

    #[test]
    fn bands_never_leave_a_gap() {
        for count in 3..=17 {
            let mut next = 0;
            for (x, width) in bands(count, PNG_WIDTH) {
                assert_eq!(x, next);
                next += width;
            }
            assert_eq!(next, PNG_WIDTH);
        }
    }

    #[test]
    fn png_shows_the_palette() {
        let mut palette = Palette::default();
        palette.set_steps(17);
        let colors = palette.colors();
        let picture = image::load_from_memory(&png(&colors).unwrap())
            .unwrap()
            .to_rgb8();
        assert_eq!(picture.dimensions(), (1200, 630));
        let at = |x, y| Rgb::from(picture.get_pixel(x, y).0);
        assert_eq!((at(0, 0), at(1199, 629)), (colors[0], colors[16]));
        assert_eq!(at(600, 300), colors[8]);
    }
}

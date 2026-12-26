//! Écriture des couleurs en code ou en image.

use crate::{
    color::{Format, Rgb},
    palette::Palette,
};

/// Des couleurs à exporter, chacune avec son nom dans le code.
#[derive(Clone)]
pub struct Sheet {
    /// Celui qui distingue plusieurs exports dans un même projet, ou vide.
    pub name: String,
    pub colors: Vec<(String, Rgb)>,
    /// Le dégradé dont elles viennent. Rien pour une palette.
    gradient: Option<Palette>,
}

impl Sheet {
    /// Les étapes, numérotées à partir de 1.
    pub fn of_gradient(gradient: &Palette, name: &str) -> Self {
        let colors = gradient.colors().into_iter().zip(1..);
        Self {
            name: name.to_owned(),
            colors: colors.map(|(color, n)| (n.to_string(), color)).collect(),
            gradient: Some(gradient.clone()),
        }
    }

    /// Les couleurs d'une palette avec leur nom, qui peut être vide : son numéro
    /// le remplace.
    pub fn of_swatches<'a>(swatches: impl Iterator<Item = (&'a str, Rgb)>, name: &str) -> Self {
        let (names, colors): (Vec<_>, Vec<_>) = swatches.unzip();
        let names = names.into_iter().zip(1..);
        let keys = distinct(names.map(|(name, n)| word(name).unwrap_or_else(|| n.to_string())));
        let colors = keys.into_iter().zip(colors).collect();
        Self {
            name: name.to_owned(),
            colors,
            gradient: None,
        }
    }

    pub fn is_gradient(&self) -> bool {
        self.gradient.is_some()
    }

    pub fn paints(&self) -> Vec<Rgb> {
        self.colors.iter().map(|(_, color)| *color).collect()
    }

    /// Le nom tel qu'on l'écrit dans du code. Rien s'il n'en reste aucune lettre.
    pub fn slug(&self) -> Option<String> {
        let slug = word(&self.name)?;
        // Aucun langage n'accepte partout un nom qui commence par un chiffre.
        Some(if slug.starts_with(char::is_numeric) {
            format!("{}-{slug}", self.usual_group())
        } else {
            slug
        })
    }

    /// Nom du groupe de couleurs, dans le code comme dans les fichiers.
    pub fn group(&self) -> String {
        self.slug().unwrap_or_else(|| self.usual_group().to_owned())
    }

    fn usual_group(&self) -> &'static str {
        match self.gradient {
            Some(_) => "gradient",
            None => "palette",
        }
    }
}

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

    /// Ce qui a un sens pour ces couleurs : une palette n'est pas un fond CSS.
    pub fn kinds(sheet: &Sheet) -> &'static [Export] {
        &Self::ALL[usize::from(!sheet.is_gradient())..]
    }

    /// Le JSON et le SVG gardent l'hexadécimal, lisible par tous les outils.
    pub fn write(self, sheet: &Sheet, format: Format) -> String {
        let Sheet {
            name,
            colors,
            gradient,
        } = sheet;
        let group = sheet.group();
        let prefix = match (sheet.slug(), gradient) {
            (Some(slug), _) => slug,
            (None, Some(_)) => "step".to_owned(),
            (None, None) => group.clone(),
        };
        let code = |color: &Rgb| format.write(*color);
        let lines = |line: &dyn Fn(&str, &Rgb) -> String| {
            let lines: Vec<_> = colors.iter().map(|(key, color)| line(key, color)).collect();
            lines.join("\n")
        };
        match self {
            Export::Css => {
                let stops: Vec<_> = colors.iter().map(|(_, color)| code(color)).collect();
                format!("background: linear-gradient(90deg, {});", stops.join(", "))
            }
            Export::Variables => format!(
                ":root {{\n{}\n}}",
                lines(&|key, color| format!("  --{prefix}-{key}: {};", code(color)))
            ),
            Export::Tailwind4 => {
                // Tailwind 4 ignore les classes écrites dans un autre alphabet.
                let group = if group.is_ascii() {
                    &group
                } else {
                    sheet.usual_group()
                };
                let keys = distinct(colors.iter().zip(1..).map(|((key, _), n)| {
                    if key.is_ascii() {
                        key.clone()
                    } else {
                        n.to_string()
                    }
                }));
                let lines: Vec<_> = keys
                    .iter()
                    .zip(colors)
                    .map(|(key, (_, color))| format!("  --color-{group}-{key}: {};", code(color)))
                    .collect();
                format!("@theme {{\n{}\n}}", lines.join("\n"))
            }
            Export::Tailwind3 => format!(
                "// tailwind.config.js\nmodule.exports = {{\n  theme: {{\n    extend: {{\n      \
                 colors: {{\n        {}: {{\n{}\n        }}\n      }}\n    }}\n  }}\n}}",
                if group.contains('-') {
                    format!("'{group}'")
                } else {
                    group
                },
                lines(&|key, color| format!("          '{key}': '{}',", code(color)))
            ),
            Export::Scss => {
                // Sans « -steps », « Océan 2 » prendrait la place de l'étape 2
                // d'« Océan ».
                let list = match (gradient, sheet.slug()) {
                    (Some(_), None) => "steps".to_owned(),
                    (Some(_), Some(slug)) => format!("{slug}-steps"),
                    (None, _) => format!("{prefix}-colors"),
                };
                format!(
                    "{}\n\n${list}: (\n{}\n);",
                    lines(&|key, color| format!("${prefix}-{key}: {};", code(color))),
                    lines(&|key, _| {
                        // Sans guillemets, « red » serait une couleur pour Sass.
                        let quote = match key.parse::<usize>() {
                            Ok(_) => "",
                            Err(_) => "\"",
                        };
                        format!("  {quote}{key}{quote}: ${prefix}-{key},")
                    })
                )
            }
            Export::Json => {
                let mut fields = Vec::new();
                if !name.is_empty() {
                    fields.push(format!("  \"name\": {}", serde_json::Value::from(&**name)));
                }
                let (open, close) = match gradient {
                    Some(gradient) => {
                        fields.push(format!(
                            "  \"from\": \"{}\",\n  \"to\": \"{}\",\n  \"mode\": \"{}\",\n  \
                             \"easing\": \"{}\",\n  \"steps\": {}",
                            gradient.from.hex(),
                            gradient.to.hex(),
                            gradient.mode.id(),
                            gradient.easing.id(),
                            colors.len(),
                        ));
                        ('[', ']')
                    }
                    None => ('{', '}'),
                };
                let list: Vec<_> = colors
                    .iter()
                    .map(|(key, color)| match gradient {
                        Some(_) => format!("    \"{}\"", color.hex()),
                        None => format!("    \"{key}\": \"{}\"", color.hex()),
                    })
                    .collect();
                fields.push(format!(
                    "  \"colors\": {open}\n{}\n  {close}",
                    list.join(",\n")
                ));
                format!("{{\n{}\n}}", fields.join(",\n"))
            }
            Export::Svg => {
                let bands: Vec<_> = bands(colors.len(), PNG_WIDTH)
                    .zip(colors)
                    .map(|((x, width), (_, color))| {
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

/// Numérote les noms déjà pris : aucune couleur n'en efface une autre.
fn distinct(names: impl Iterator<Item = String>) -> Vec<String> {
    // Pris par la liste SCSS.
    let mut taken = vec!["colors".to_owned()];
    for name in names {
        let mut free = name.clone();
        for n in 2.. {
            if !taken.contains(&free) {
                break;
            }
            free = format!("{name}-{n}");
        }
        taken.push(free);
    }
    taken.split_off(1)
}

/// Un nom tel qu'on l'écrit dans du code : « Bleu océan » donne `bleu-ocean`.
/// Rien s'il n'en reste aucune lettre.
fn word(name: &str) -> Option<String> {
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
    (!slug.is_empty()).then(|| slug.to_owned())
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
        export.write(&Sheet::of_gradient(&gray(), ""), Format::Hex)
    }

    #[test]
    fn css_holds_every_stop() {
        assert_eq!(
            write(Export::Css),
            "background: linear-gradient(90deg, #000000, #808080, #FFFFFF);"
        );
        assert_eq!(
            Export::Css.write(&Sheet::of_gradient(&gray(), ""), Format::Rgb),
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
        let json = Export::Json.write(&Sheet::of_gradient(&gray(), ""), Format::Oklch);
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
        let named =
            |export: Export, name| export.write(&Sheet::of_gradient(&gray(), name), Format::Hex);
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
            let slug = Sheet::of_gradient(&gray(), name).slug();
            assert_eq!(slug.as_deref(), expected, "{name:?}");
        }
    }

    fn site(name: &str) -> Sheet {
        let swatches = [
            ("Fond clair", Rgb::WHITE),
            ("", Rgb::new(255, 0, 0)),
            ("red", Rgb::BLACK),
        ];
        Sheet::of_swatches(swatches.into_iter(), name)
    }

    #[test]
    fn palettes_use_the_name_of_each_color() {
        let write = |export: Export, name| export.write(&site(name), Format::Hex);
        assert_eq!(
            write(Export::Variables, "Mon site"),
            ":root {\n  --mon-site-fond-clair: #FFFFFF;\n  --mon-site-2: #FF0000;\n  \
             --mon-site-red: #000000;\n}"
        );
        assert!(write(Export::Tailwind4, "").contains("--color-palette-fond-clair: #FFFFFF;"));
        assert!(write(Export::Tailwind3, "2024").contains("'palette-2024': {\n"));
        assert_eq!(
            write(Export::Scss, ""),
            "$palette-fond-clair: #FFFFFF;\n$palette-2: #FF0000;\n$palette-red: #000000;\n\n\
             $palette-colors: (\n  \"fond-clair\": $palette-fond-clair,\n  2: $palette-2,\n  \
             \"red\": $palette-red,\n);"
        );
        let json: serde_json::Value =
            serde_json::from_str(&write(Export::Json, "Mon site")).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "name": "Mon site",
                "colors": { "fond-clair": "#FFFFFF", "2": "#FF0000", "red": "#000000" },
            })
        );
        assert!(!Export::kinds(&site("")).contains(&Export::Css));
        assert_eq!(Export::kinds(&Sheet::of_gradient(&gray(), "")), Export::ALL);
    }

    #[test]
    fn two_colors_never_share_a_name() {
        let names = ["Fond", "fond", "Fond !", "colors", "море", "2"];
        let swatches = names.into_iter().map(|name| (name, Rgb::BLACK));
        let sheet = Sheet::of_swatches(swatches, "");
        let keys: Vec<_> = sheet.colors.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(keys, ["fond", "fond-2", "fond-3", "colors-2", "море", "2"]);
        // Le numéro remplace un nom que Tailwind 4 ne lirait pas.
        let tailwind = Export::Tailwind4.write(&sheet, Format::Hex);
        assert!(tailwind.contains("--color-palette-5: #000000;"));
        let swatches = [("2", Rgb::BLACK), ("море", Rgb::WHITE)].into_iter();
        let tailwind = Export::Tailwind4.write(&Sheet::of_swatches(swatches, ""), Format::Hex);
        assert!(tailwind.contains("-2: #000000;") && tailwind.contains("-2-2: #FFFFFF;"));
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

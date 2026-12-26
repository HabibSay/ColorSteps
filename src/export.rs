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

    /// Le JSON et le SVG gardent l'hexadécimal, lisible par tous les outils.
    pub fn write(self, palette: &Palette, format: Format) -> String {
        let colors = palette.colors();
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
                lines(&|n, c| format!("  --step-{n}: {};", code(c)))
            ),
            Export::Tailwind4 => format!(
                "@theme {{\n{}\n}}",
                lines(&|n, c| format!("  --color-gradient-{n}: {};", code(c)))
            ),
            Export::Tailwind3 => format!(
                "// tailwind.config.js\nmodule.exports = {{\n  theme: {{\n    extend: {{\n      \
                 colors: {{\n        gradient: {{\n{}\n        }}\n      }}\n    }}\n  }}\n}}",
                lines(&|n, c| format!("          '{n}': '{}',", code(c)))
            ),
            Export::Scss => format!(
                "{}\n\n$steps: (\n{}\n);",
                lines(&|n, c| format!("$step-{n}: {};", code(c))),
                lines(&|n, _| format!("  {n}: $step-{n},"))
            ),
            Export::Json => {
                let list: Vec<_> = colors
                    .iter()
                    .map(|color| format!("    \"{}\"", color.hex()))
                    .collect();
                format!(
                    "{{\n  \"from\": \"{}\",\n  \"to\": \"{}\",\n  \"mode\": \"{}\",\n  \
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
        export.write(&gray(), Format::Hex)
    }

    #[test]
    fn css_holds_every_stop() {
        assert_eq!(
            write(Export::Css),
            "background: linear-gradient(90deg, #000000, #808080, #FFFFFF);"
        );
        assert_eq!(
            Export::Css.write(&gray(), Format::Rgb),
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
        let json = Export::Json.write(&gray(), Format::Oklch);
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

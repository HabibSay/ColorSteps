//! Fichiers pour les logiciels de dessin.

use crate::{
    color::Rgb,
    export::{self, PNG_HEIGHT, PNG_WIDTH, Sheet, bands},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum File {
    Image,
    /// Nuancier lu par Photoshop, Illustrator et InDesign.
    Adobe,
    /// Variables de couleur, à déposer dans une collection.
    Figma,
    /// Document avec les bandes et leurs variables de couleur.
    Sketch,
}

impl File {
    pub const ALL: [File; 4] = [File::Image, File::Adobe, File::Figma, File::Sketch];

    pub fn extension(self) -> &'static str {
        match self {
            File::Image => "png",
            File::Adobe => "ase",
            File::Figma => "json",
            File::Sketch => "sketch",
        }
    }

    /// Nom proposé à l'enregistrement. Illustrator donne celui du fichier au
    /// nuancier : il s'appelle donc comme son groupe.
    pub fn file_name(self, sheet: &Sheet) -> String {
        let refused = |letter: char| letter.is_control() || r#"\/:*?"<>|"#.contains(letter);
        let name = match self {
            File::Adobe => library(sheet).replace(refused, "-"),
            _ => sheet.slug().unwrap_or_else(|| "colorsteps".to_owned()),
        };
        format!("{name}.{}", self.extension())
    }

    pub fn write(self, sheet: &Sheet) -> anyhow::Result<Vec<u8>> {
        match self {
            File::Image => Ok(export::png(&sheet.paints())?),
            File::Adobe => Ok(adobe(sheet)),
            File::Figma => Ok(figma(sheet).into_bytes()),
            File::Sketch => sketch(sheet),
        }
    }
}

/// Titre donné à la page.
fn title(sheet: &Sheet) -> &str {
    match sheet.name.as_str() {
        "" => "ColorSteps",
        name => name,
    }
}

/// Nom du nuancier dans un logiciel Adobe, où il s'ajoute à tous les autres.
pub(crate) fn library(sheet: &Sheet) -> String {
    match sheet.name.as_str() {
        "" => "ColorSteps".to_owned(),
        name => format!("ColorSteps - {name}"),
    }
}

/// Nom de chaque couleur dans ce nuancier.
fn names(sheet: &Sheet) -> impl Iterator<Item = (String, Rgb)> {
    let prefix = sheet.slug().map_or(String::new(), |slug| slug + "-");
    let named =
        move |(key, color): &(String, Rgb)| (format!("{prefix}{key} {}", color.hex()), *color);
    sheet.colors.iter().map(named)
}

/// Part de chaque canal, de 0 à 1.
fn channels(color: Rgb) -> [f64; 3] {
    [color.r, color.g, color.b].map(|channel| f64::from(channel) / 255.)
}

/// Adobe ne documente pas ce format. Tout y est en gros-boutiste, et les noms
/// en UTF-16 avec un zéro final compté dans leur longueur.
fn adobe(sheet: &Sheet) -> Vec<u8> {
    const GROUP: u16 = 0xC001;
    const GROUP_END: u16 = 0xC002;
    const COLOR: u16 = 0x0001;
    /// Couleur ordinaire, ni globale ni ton direct.
    const NORMAL: u16 = 2;

    fn name(text: &str) -> Vec<u8> {
        let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
        let length = units.len() as u16;
        [length]
            .into_iter()
            .chain(units)
            .flat_map(u16::to_be_bytes)
            .collect()
    }

    let mut bytes = b"ASEF".to_vec();
    bytes.extend([0, 1, 0, 0]);
    bytes.extend((sheet.colors.len() as u32 + 2).to_be_bytes());
    let mut block = |kind: u16, content: &[u8]| {
        bytes.extend(kind.to_be_bytes());
        bytes.extend((content.len() as u32).to_be_bytes());
        bytes.extend(content);
    };
    block(GROUP, &name(&library(sheet)));
    for (text, color) in names(sheet) {
        let mut content = name(&text);
        content.extend(b"RGB ");
        for channel in channels(color) {
            content.extend((channel as f32).to_be_bytes());
        }
        content.extend(NORMAL.to_be_bytes());
        block(COLOR, &content);
    }
    block(GROUP_END, &[]);
    bytes
}

/// Le nuancier propre à Photoshop, le seul dont Adobe publie le format :
/// <https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/>
pub(crate) fn photoshop(sheet: &Sheet) -> Vec<u8> {
    const RGB: u16 = 0;
    let mut words = Vec::new();
    // La première version ignore les noms, la seconde les ajoute.
    for version in [1, 2] {
        words.extend([version, sheet.colors.len() as u16]);
        for (name, color) in names(sheet) {
            let [r, g, b] = [color.r, color.g, color.b].map(|channel| u16::from(channel) * 257);
            words.extend([RGB, r, g, b, 0]);
            if version == 2 {
                let units: Vec<u16> = name.encode_utf16().chain([0]).collect();
                words.extend([0, units.len() as u16]);
                words.extend(units);
            }
        }
    }
    words.into_iter().flat_map(u16::to_be_bytes).collect()
}

/// Les règles d'import de Figma :
/// <https://help.figma.com/hc/en-us/articles/15343816063383-Modes-for-variables>
fn figma(sheet: &Sheet) -> String {
    // Écrit à la main : serde_json rangerait « 10 » avant « 2 ».
    let colors: Vec<_> = sheet
        .colors
        .iter()
        .map(|(key, color)| {
            let value = json!({
                "colorSpace": "srgb",
                "components": channels(*color),
                "alpha": 1,
                "hex": color.hex(),
            });
            format!("    \"{key}\": {{ \"$type\": \"color\", \"$value\": {value} }}")
        })
        .collect();
    format!(
        "{{\n  \"{}\": {{\n{}\n  }}\n}}\n",
        sheet.group(),
        colors.join(",\n")
    )
}

/// Le format est publié par Sketch : <https://developer.sketch.com/file-format/>
fn sketch(sheet: &Sheet) -> anyhow::Result<Vec<u8>> {
    let (title, group) = (title(sheet), sheet.group());
    // Les identifiants dépendent du nom et des couleurs : deux dégradés ouverts comme
    // bibliothèques ne se confondent pas.
    let palette: String = sheet.paints().iter().map(|color| color.hex()).collect();
    let id = |part: &str| {
        let hash = Sha256::digest(format!("{}{palette}/{part}", sheet.name));
        let hex: String = hash[..16]
            .iter()
            .map(|byte| format!("{byte:02X}"))
            .collect();
        format!(
            "{}-{}-{}-{}-{}",
            &hex[..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..]
        )
    };
    let paint = |color: Rgb| {
        let [red, green, blue] = channels(color);
        json!({ "_class": "color", "alpha": 1, "red": red, "green": green, "blue": blue })
    };

    let swatches: Vec<_> = sheet
        .colors
        .iter()
        .map(|(key, color)| {
            json!({
                "_class": "swatch",
                "do_objectID": id(&format!("swatch {key}")),
                "name": format!("{group}/{key}"),
                "value": paint(*color),
            })
        })
        .collect();
    let corners = json!(["{0, 0}", "{1, 0}", "{1, 1}", "{0, 1}"].map(corner));
    let layers: Vec<_> = sheet
        .colors
        .iter()
        .zip(bands(sheet.colors.len(), PNG_WIDTH))
        .map(|((key, color), (x, width))| {
            let mut fill = paint(*color);
            fill["swatchID"] = id(&format!("swatch {key}")).into();
            let mut layer = layer("rectangle", &format!("{key} {}", color.hex()));
            merge(
                &mut layer,
                json!({
                    "do_objectID": id(&format!("layer {key}")),
                    "frame": rect(x, width, PNG_HEIGHT),
                    "edited": false,
                    "isClosed": true,
                    "pointRadiusBehaviour": 1,
                    "fixedRadius": 0,
                    "hasConvertedToNewRoundCorners": true,
                    "needsConvertionToNewRoundCorners": false,
                    "points": corners,
                    "style": style(id(&format!("style {key}")), fill),
                }),
            );
            layer
        })
        .collect();

    let mut page = layer("page", title);
    merge(
        &mut page,
        json!({
            "do_objectID": id("page"),
            "frame": rect(0, 0, 0),
            "hasClickThrough": true,
            "horizontalRulerData": { "_class": "rulerData", "base": 0, "guides": [] },
            "verticalRulerData": { "_class": "rulerData", "base": 0, "guides": [] },
            "layers": layers,
        }),
    );
    let page_path = format!("pages/{}", id("page"));
    let document = json!({
        "_class": "document",
        "do_objectID": id("document"),
        "assets": {
            "_class": "assetCollection",
            "do_objectID": id("assets"),
            "colorAssets": [], "gradientAssets": [], "images": [],
            "colors": [], "gradients": [], "exportPresets": [],
        },
        // sRGB.
        "colorSpace": 1,
        "currentPageIndex": 0,
        "foreignLayerStyles": [],
        "foreignSymbols": [],
        "foreignTextStyles": [],
        "foreignSwatches": [],
        "layerStyles": { "_class": "sharedStyleContainer", "objects": [] },
        "layerTextStyles": { "_class": "sharedTextStyleContainer", "objects": [] },
        "sharedSwatches": { "_class": "swatchContainer", "objects": swatches },
        "perDocumentLibraries": [],
        "pages": [{
            "_class": "MSJSONFileReference",
            "_ref_class": "MSImmutablePage",
            "_ref": page_path,
        }],
    });
    // La version du format décrite par le schéma 6.5.0 de Sketch.
    let app = json!({
        "app": "com.bohemiancoding.sketch3",
        "appVersion": "99",
        "build": 0,
        "commit": "",
        "compatibilityVersion": 99,
        "variant": "NONAPPSTORE",
        "version": 146,
    });
    let mut meta = app.clone();
    merge(
        &mut meta,
        json!({
            "autosaved": 0,
            "created": app,
            "pagesAndArtboards": { id("page"): { "name": title, "artboards": {} } },
            "saveHistory": [],
        }),
    );

    let user = json!({ "document": { "pageListHeight": 85, "pageListCollapsed": 0 } });

    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (path, content) in [
        ("document.json", document),
        ("meta.json", meta),
        ("user.json", user),
        (&format!("{page_path}.json"), page),
    ] {
        archive.start_file(path, stored)?;
        archive.write_all(content.to_string().as_bytes())?;
    }
    Ok(archive.finish()?.into_inner())
}

/// Ce que la page et les rectangles ont en commun.
fn layer(class: &str, name: &str) -> Value {
    json!({
        "_class": class,
        "name": name,
        "nameIsFixed": true,
        "booleanOperation": -1,
        "exportOptions": {
            "_class": "exportOptions",
            "exportFormats": [], "includedLayerIds": [],
            "layerOptions": 0, "shouldTrim": false,
        },
        "isFixedToViewport": false,
        "isFlippedHorizontal": false,
        "isFlippedVertical": false,
        "isLocked": false,
        "isTemplate": false,
        "isVisible": true,
        "layerListExpandedType": 0,
        "resizingConstraint": 63,
        "resizingType": 0,
        "rotation": 0,
        "shouldBreakMaskChain": false,
    })
}

fn rect(x: u32, width: u32, height: u32) -> Value {
    json!({
        "_class": "rect", "constrainProportions": false,
        "x": x, "y": 0, "width": width, "height": height,
    })
}

fn corner(point: &str) -> Value {
    json!({
        "_class": "curvePoint",
        "cornerRadius": 0, "cornerStyle": 0, "curveMode": 1,
        "curveFrom": point, "curveTo": point, "point": point,
        "hasCurveFrom": false, "hasCurveTo": false,
    })
}

fn style(id: String, color: Value) -> Value {
    let context = json!({ "_class": "graphicsContextSettings", "blendMode": 0, "opacity": 1 });
    json!({
        "_class": "style",
        "do_objectID": id,
        "borderOptions": {
            "_class": "borderOptions", "isEnabled": true,
            "dashPattern": [], "lineCapStyle": 0, "lineJoinStyle": 0,
        },
        "colorControls": {
            "_class": "colorControls", "isEnabled": false,
            "brightness": 0, "contrast": 1, "hue": 0, "saturation": 1,
        },
        "contextSettings": context,
        "startMarkerType": 0,
        "endMarkerType": 0,
        "miterLimit": 10,
        "windingRule": 1,
        "innerShadows": [],
        "fills": [{
            "_class": "fill",
            "isEnabled": true,
            "fillType": 0,
            "color": color,
            "contextSettings": context,
            // Obligatoire même pour un aplat.
            "gradient": {
                "_class": "gradient", "gradientType": 0, "elipseLength": 0,
                "from": "{0.5, 0}", "to": "{0.5, 1}",
                "stops": [{ "_class": "gradientStop", "color": color, "position": 0 }],
            },
            "noiseIndex": 0,
            "noiseIntensity": 0,
            "patternFillType": 1,
            "patternTileScale": 1,
        }],
    })
}

fn merge(object: &mut Value, more: Value) {
    if let (Value::Object(object), Value::Object(more)) = (object, more) {
        object.extend(more);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const COLORS: [Rgb; 3] = [
        Rgb::BLACK,
        Rgb {
            r: 255,
            g: 51,
            b: 0,
        },
        Rgb::WHITE,
    ];

    /// Des couleurs numérotées, comme les étapes d'un dégradé.
    fn sheet(colors: &[Rgb], name: &str) -> Sheet {
        Sheet::of_swatches(colors.iter().map(|color| ("", *color)), name)
    }

    #[test]
    fn adobe_swatches_match_the_format_byte_for_byte() {
        let bytes = File::Adobe.write(&sheet(&COLORS[1..2], "")).unwrap();
        let expected: Vec<u8> = [
            &b"ASEF\x00\x01\x00\x00\x00\x00\x00\x03"[..],
            // Groupe « ColorSteps ».
            b"\xC0\x01\x00\x00\x00\x18\x00\x0B",
            b"\0C\0o\0l\0o\0r\0S\0t\0e\0p\0s\0\0",
            // Couleur « 1 #FF3300 » : 1, 0,2 et 0.
            b"\x00\x01\x00\x00\x00\x28\x00\x0A",
            b"\x001\0 \0#\0F\0F\x003\x003\x000\x000\0\0",
            b"RGB \x3F\x80\x00\x00\x3E\x4C\xCC\xCD\x00\x00\x00\x00\x00\x02",
            // Fin du groupe.
            b"\xC0\x02\x00\x00\x00\x00",
        ]
        .concat();
        assert_eq!(bytes, expected);
    }

    #[test]
    fn photoshop_swatches_match_the_format_byte_for_byte() {
        let color = b"\x00\x00\xFF\xFF\x33\x33\x00\x00\x00\x00";
        let expected: Vec<u8> = [
            &b"\x00\x01\x00\x01"[..],
            color,
            b"\x00\x02\x00\x01",
            color,
            // Couleur « 1 #FF3300 », zéro final compris.
            b"\x00\x00\x00\x0A\x001\0 \0#\0F\0F\x003\x003\x000\x000\0\0",
        ]
        .concat();
        assert_eq!(photoshop(&sheet(&COLORS[1..2], "")), expected);
    }

    #[test]
    fn figma_variables_keep_their_order_and_exact_colors() {
        let colors: Vec<_> = (0..12)
            .map(|n| Rgb {
                r: n,
                g: 51,
                b: 255,
            })
            .collect();
        let text = String::from_utf8(File::Figma.write(&sheet(&colors, "")).unwrap()).unwrap();
        let place = |n: usize| text.find(&format!("\"{n}\": {{")).unwrap();
        assert!((1..=12).map(place).is_sorted());

        let value: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            value["palette"]["1"],
            json!({
                "$type": "color",
                "$value": {
                    "colorSpace": "srgb", "components": [0.0, 0.2, 1.0],
                    "alpha": 1, "hex": "#0033FF",
                },
            })
        );
    }

    fn unpack(bytes: Vec<u8>) -> impl FnMut(&str) -> Value {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        move |path| serde_json::from_reader(archive.by_name(path).unwrap()).unwrap()
    }

    #[test]
    fn sketch_layers_use_the_color_variables() {
        let mut read = unpack(File::Sketch.write(&sheet(&COLORS, "")).unwrap());
        let document = read("document.json");
        let page_path = document["pages"][0]["_ref"].as_str().unwrap();
        let page = read(&format!("{page_path}.json"));
        let id = page["do_objectID"].as_str().unwrap();
        assert_eq!(page_path, format!("pages/{id}"));
        assert!(read("meta.json")["pagesAndArtboards"][id].is_object());
        assert!(read("user.json")["document"].is_object());

        let swatches = document["sharedSwatches"]["objects"].as_array().unwrap();
        let layers = page["layers"].as_array().unwrap();
        assert_eq!((swatches.len(), layers.len()), (3, 3));
        for (swatch, layer) in swatches.iter().zip(layers) {
            let mut color = layer["style"]["fills"][0]["color"].clone();
            let used = color.as_object_mut().unwrap().remove("swatchID").unwrap();
            assert_eq!(used, swatch["do_objectID"]);
            assert_eq!(color, swatch["value"]);
        }
        assert_eq!(swatches[1]["name"], "palette/2");
        assert_eq!(swatches[1]["value"]["green"], 0.2);
        assert_eq!(layers[2]["frame"]["x"], 800);
    }

    #[test]
    fn files_carry_the_gradient_s_name() {
        let name = "Bleu {océan}.";
        let adobe = File::Adobe.write(&sheet(&COLORS, name)).unwrap();
        let holds = |text: &str| {
            let text: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
            adobe.windows(text.len()).any(|part| part == text)
        };
        assert!(holds("ColorSteps - Bleu {océan}.\0") && holds("\u{15}bleu-ocean-1 #000000\0"));

        let figma = File::Figma.write(&sheet(&COLORS, name)).unwrap();
        let figma: Value = serde_json::from_slice(&figma).unwrap();
        assert!(figma["bleu-ocean"]["3"].is_object());

        let mut read = unpack(File::Sketch.write(&sheet(&COLORS, name)).unwrap());
        let document = read("document.json");
        let swatches = &document["sharedSwatches"]["objects"];
        assert_eq!(swatches[2]["name"], "bleu-ocean/3");
        let page = document["pages"][0]["_ref"].as_str().unwrap();
        assert_eq!(read(&format!("{page}.json"))["name"], name);
    }

    #[test]
    fn suggested_names_are_accepted_everywhere() {
        for (name, adobe, figma) in [
            ("", "ColorSteps.ase", "colorsteps.json"),
            ("Océan", "ColorSteps - Océan.ase", "ocean.json"),
            (
                r#"a/b\c: "d"?"#,
                "ColorSteps - a-b-c- -d--.ase",
                "a-b-c-d.json",
            ),
        ] {
            let sheet = sheet(&COLORS, name);
            assert_eq!(File::Adobe.file_name(&sheet), adobe);
            assert_eq!(File::Figma.file_name(&sheet), figma);
        }
    }

    #[test]
    fn files_carry_the_name_of_each_color() {
        let swatches = [("Fond clair", Rgb::WHITE), ("", Rgb::BLACK)];
        let sheet = Sheet::of_swatches(swatches.into_iter(), "Mon site");
        let figma = File::Figma.write(&sheet).unwrap();
        let figma: Value = serde_json::from_slice(&figma).unwrap();
        let colors = figma["mon-site"].as_object().unwrap();
        assert!(colors.contains_key("fond-clair") && colors.contains_key("2"));
        let document = unpack(File::Sketch.write(&sheet).unwrap())("document.json");
        let swatch = &document["sharedSwatches"]["objects"][0];
        assert_eq!(swatch["name"], "mon-site/fond-clair");
    }

    #[test]
    fn sketch_identifiers_are_unique() {
        fn collect(value: &Value, ids: &mut Vec<String>) {
            match value {
                Value::Object(object) => {
                    ids.extend(object.get("do_objectID").map(|id| id.to_string()));
                    object.values().for_each(|value| collect(value, ids));
                }
                Value::Array(list) => list.iter().for_each(|value| collect(value, ids)),
                _ => {}
            }
        }
        let mut ids = Vec::new();
        for (colors, name) in [(&COLORS[..], ""), (&COLORS[..2], ""), (&COLORS, "Océan")] {
            let mut read = unpack(File::Sketch.write(&sheet(colors, name)).unwrap());
            let document = read("document.json");
            let page = document["pages"][0]["_ref"].as_str().unwrap();
            collect(&read(&format!("{page}.json")), &mut ids);
            collect(&document, &mut ids);
        }
        assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len());
    }
}

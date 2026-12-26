//! Le moteur de l'application, appelé par la page du site.
//!
//! Les fichiers sont ceux de l'application et non une copie : la démo donne
//! donc exactement les mêmes codes. La page envoie une demande en JSON et
//! reçoit tout ce qu'elle affiche.

#[allow(dead_code)]
#[path = "../../../src/color/mod.rs"]
pub mod color;
#[allow(dead_code)]
#[path = "../../../src/export.rs"]
pub mod export;
#[allow(dead_code)]
#[path = "../../../src/palette.rs"]
pub mod palette;

use color::{Format, Mode, Rgb, contrast, ink, parse};
use export::Export;
use palette::{Palette, StepKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Sections colorées de la page, plus la dernière bande de la démo.
const PAGE_STEPS: usize = 7;

#[derive(Deserialize)]
struct Request {
    palette: Palette,
    #[serde(default)]
    format: Format,
    #[serde(default)]
    action: Option<Action>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Action {
    /// Couleur saisie au clavier, dans n'importe quelle écriture CSS.
    From(String),
    To(String),
    Paint(usize, String),
    Lock(usize),
    Swap,
}

#[derive(Serialize)]
struct Reply {
    palette: Palette,
    steps: Vec<Band>,
    modes: BTreeMap<&'static str, Vec<Swatch>>,
    page: Vec<Swatch>,
    exports: Vec<(&'static str, String)>,
}

#[derive(Serialize)]
struct Swatch {
    color: Rgb,
    ink: Rgb,
}

#[derive(Serialize)]
struct Band {
    #[serde(flatten)]
    swatch: Swatch,
    code: String,
    contrast: f64,
    end: bool,
    locked: bool,
}

impl From<Rgb> for Swatch {
    fn from(color: Rgb) -> Self {
        Self {
            color,
            ink: ink(color),
        }
    }
}

fn swatches(palette: &Palette) -> Vec<Swatch> {
    palette.colors().into_iter().map(Swatch::from).collect()
}

/// Rien si la demande est illisible, par exemple une couleur en cours de saisie.
pub fn answer(request: &[u8]) -> Option<Vec<u8>> {
    let Request {
        mut palette,
        format,
        action,
    } = serde_json::from_slice(request).ok()?;
    palette.sanitize();
    match action {
        Some(Action::From(text)) => palette.from = parse(&text)?,
        Some(Action::To(text)) => palette.to = parse(&text)?,
        Some(Action::Paint(index, text)) => palette.set_step_color(index, parse(&text)?),
        Some(Action::Lock(index)) => palette.toggle_lock(index),
        Some(Action::Swap) => palette.swap(),
        None => {}
    }
    let steps = palette
        .ramp()
        .into_iter()
        .map(|step| Band {
            swatch: step.color.into(),
            code: format.write(step.color),
            contrast: contrast(step.color, ink(step.color)),
            end: step.kind == StepKind::End,
            locked: step.kind == StepKind::Locked,
        })
        .collect();
    let modes = Mode::ALL
        .into_iter()
        .map(|mode| {
            let mut palette = palette.clone();
            palette.mode = mode;
            (mode.id(), swatches(&palette))
        })
        .collect();
    let mut page = palette.clone();
    page.set_steps(PAGE_STEPS);
    let exports = Export::ALL
        .into_iter()
        .map(|export| (export.label(), export.write(&palette, format)))
        .collect();
    serde_json::to_vec(&Reply {
        steps,
        modes,
        page: swatches(&page),
        exports,
        palette,
    })
    .ok()
}

/// Réserve la place d'une demande.
#[unsafe(no_mangle)]
pub extern "C" fn reserve(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()).cast()
}

/// Répond à la demande écrite à `request`. Le résultat commence par sa longueur
/// sur quatre octets ; il est vide si la demande est illisible.
///
/// # Safety
///
/// `request` vient de `reserve(len)` et n'est plus utilisé ensuite.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ask(request: *mut u8, len: usize) -> *mut u8 {
    // SAFETY : garanti par l'appelant, voir ci-dessus.
    let request = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(request, len)) };
    let reply = answer(&request).unwrap_or_default();
    let mut framed = (reply.len() as u32).to_le_bytes().to_vec();
    framed.extend(reply);
    Box::into_raw(framed.into_boxed_slice()).cast()
}

/// Libère une réponse de `ask` une fois lue.
///
/// # Safety
///
/// `reply` vient de `ask` et `len` est la longueur annoncée, plus quatre.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn release(reply: *mut u8, len: usize) {
    // SAFETY : garanti par l'appelant, voir ci-dessus.
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(reply, len)) });
}

#[cfg(test)]
mod tests {
    use super::answer;
    use serde_json::{Value, json};

    fn ask(request: Value) -> Option<Value> {
        answer(request.to_string().as_bytes()).map(|reply| serde_json::from_slice(&reply).unwrap())
    }

    fn palette() -> Value {
        json!({ "from": "#0EBEFF", "to": "#FF42B3", "steps": 5 })
    }

    #[test]
    fn a_reply_holds_everything_the_page_shows() {
        let reply = ask(json!({ "palette": palette(), "format": "rgb" })).unwrap();
        assert_eq!(reply["steps"].as_array().unwrap().len(), 5);
        assert_eq!(reply["steps"][0]["code"], "rgb(14, 190, 255)");
        assert_eq!(reply["steps"][0]["ink"], "#000000");
        assert_eq!(reply["steps"][0]["end"], true);
        assert_eq!(reply["steps"][2]["color"], "#BC91D9");
        assert_eq!(reply["modes"]["oklab"][2]["color"], "#BC91D9");
        assert_ne!(reply["modes"]["rgb"][2]["color"], "#BC91D9");
        assert_eq!(reply["page"].as_array().unwrap().len(), 7);
        assert_eq!(reply["exports"].as_array().unwrap().len(), 7);
    }

    #[test]
    fn actions_change_the_palette_sent_back() {
        let act = |action: Value| {
            ask(json!({ "palette": palette(), "action": action })).unwrap()["palette"].clone()
        };
        assert_eq!(act(json!({ "from": "rebeccapurple" }))["from"], "#663399");
        assert_eq!(act(json!({ "to": "hsl(0 100% 50%)" }))["to"], "#FF0000");
        assert_eq!(act(json!("swap"))["from"], "#FF42B3");
        assert_eq!(act(json!({ "lock": 2 }))["anchors"][0]["color"], "#BC91D9");
        assert_eq!(
            act(json!({ "paint": [2, "#FFD166"] }))["anchors"][0]["color"],
            "#FFD166"
        );
    }

    #[test]
    fn unreadable_requests_get_no_reply() {
        assert!(ask(json!({ "palette": palette(), "action": { "from": "#0EB" } })).is_some());
        assert!(ask(json!({ "palette": palette(), "action": { "from": "#0EBE1" } })).is_none());
        assert!(answer(b"{").is_none());
    }
}

//! Le moteur de l'application, appelé par la page du site et par le plugin Figma.
//!
//! Les fichiers sont ceux de l'application et non une copie : la démo donne
//! donc exactement les mêmes codes. La page envoie une demande en JSON et
//! reçoit tout ce qu'elle affiche.
//!
//! La démo donne un aperçu, pas l'application entière : cinq étapes au plus et
//! trois exports. Le plugin va jusqu'à quinze, avec l'option `full` : au-delà, les
//! codes ne tiennent plus dans sa fenêtre.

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
use export::{Export, Sheet};
use palette::{Palette, Step, StepKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const STEPS: usize = if cfg!(feature = "full") { 15 } else { 5 };
const EXPORTS: [Export; 3] = [Export::Css, Export::Variables, Export::Svg];

#[derive(Deserialize)]
struct Request {
    palette: Palette,
    #[serde(default)]
    name: String,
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
    Swap,
    /// Change une étape, qui se verrouille.
    Step(usize, String),
    /// Verrouille une étape, ou la libère.
    Lock(usize),
}

#[derive(Serialize)]
struct Reply {
    /// Le nom du dégradé dans les exports.
    group: String,
    palette: Palette,
    steps: Vec<Band>,
    modes: BTreeMap<&'static str, Vec<Rgb>>,
    exports: Vec<(&'static str, String)>,
}

#[derive(Serialize)]
struct Band {
    color: Rgb,
    ink: Rgb,
    code: String,
    contrast: f64,
    locked: bool,
}

/// Rien si la demande est illisible, par exemple une couleur en cours de saisie.
pub fn answer(request: &[u8]) -> Option<Vec<u8>> {
    let Request {
        mut palette,
        name,
        format,
        action,
    } = serde_json::from_slice(request).ok()?;
    palette.sanitize();
    if palette.steps() > STEPS {
        palette.set_steps(STEPS);
    }
    match action {
        Some(Action::From(text)) => palette.from = parse(&text)?,
        Some(Action::To(text)) => palette.to = parse(&text)?,
        Some(Action::Swap) => palette.swap(),
        Some(Action::Step(index, text)) => palette.set_step_color(index, parse(&text)?),
        Some(Action::Lock(index)) => palette.toggle_lock(index),
        None => {}
    }
    let steps = palette
        .ramp()
        .into_iter()
        .map(|Step { color, kind }| Band {
            color,
            ink: ink(color),
            code: format.write(color),
            contrast: contrast(color, ink(color)),
            locked: kind == StepKind::Locked,
        })
        .collect();
    let modes = Mode::ALL
        .into_iter()
        .map(|mode| {
            let mut palette = palette.clone();
            palette.mode = mode;
            (mode.id(), palette.colors())
        })
        .collect();
    let sheet = Sheet::of_gradient(&palette, &name);
    let exports = EXPORTS
        .into_iter()
        .map(|export| (export.label(), export.write(&sheet, format)))
        .collect();
    serde_json::to_vec(&Reply {
        group: sheet.group(),
        steps,
        modes,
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
        assert_eq!(reply["steps"][2]["color"], "#BC91D9");
        assert_eq!(reply["modes"]["oklab"][2], "#BC91D9");
        assert_ne!(reply["modes"]["rgb"][2], "#BC91D9");
    }

    #[test]
    fn the_group_follows_the_name() {
        let group = |name| ask(json!({ "palette": palette(), "name": name })).unwrap();
        assert_eq!(group("Bleu Océan")["group"], "bleu-ocean");
        assert_eq!(group("")["group"], "gradient");
    }

    #[test]
    #[cfg(feature = "full")]
    fn the_plugin_stops_at_fifteen_steps() {
        let many = json!({ "from": "#0EBEFF", "to": "#FF42B3", "steps": 17 });
        let reply = ask(json!({ "palette": many })).unwrap();
        assert_eq!(reply["steps"].as_array().unwrap().len(), 15);
    }

    #[test]
    fn a_step_locks_on_its_color_and_lets_go() {
        let act = |palette: &Value, action: Value| {
            ask(json!({ "palette": palette, "action": action })).unwrap()
        };
        let reply = act(&palette(), json!({ "step": [2, "gold"] }));
        assert_eq!(reply["steps"][2]["color"], "#FFD700");
        let locked = |reply: &Value| {
            let steps = reply["steps"].as_array().unwrap().clone();
            steps
                .iter()
                .map(|step| step["locked"] == true)
                .collect::<Vec<_>>()
        };
        assert_eq!(locked(&reply), [false, false, true, false, false]);
        let reply = act(&reply["palette"], json!({ "lock": 2 }));
        assert_eq!(locked(&reply), [false; 5]);
        assert_eq!(reply["steps"][2]["color"], "#BC91D9");
        // Les extrémités sont les deux couleurs choisies.
        let reply = act(&palette(), json!({ "step": [4, "gold"] }));
        assert_eq!(reply["palette"]["to"], "#FFD700");
        assert_eq!(locked(&act(&palette(), json!({ "lock": 0 }))), [false; 5]);
    }

    #[test]
    #[cfg(not(feature = "full"))]
    fn the_demo_stops_at_five_steps_and_three_exports() {
        let many = json!({ "from": "#0EBEFF", "to": "#FF42B3", "steps": 17 });
        let reply = ask(json!({ "palette": many })).unwrap();
        assert_eq!(reply["steps"].as_array().unwrap().len(), 5);
        assert_eq!(reply["palette"]["steps"], 5);
        let exports = reply["exports"].as_array().unwrap();
        let names: Vec<_> = exports.iter().map(|export| &export[0]).collect();
        assert_eq!(names, ["CSS", "Variables", "SVG"]);
    }

    #[test]
    fn actions_change_the_palette_sent_back() {
        let act = |action: Value| {
            ask(json!({ "palette": palette(), "action": action })).unwrap()["palette"].clone()
        };
        assert_eq!(act(json!({ "from": "rebeccapurple" }))["from"], "#663399");
        assert_eq!(act(json!({ "to": "hsl(0 100% 50%)" }))["to"], "#FF0000");
        assert_eq!(act(json!("swap"))["from"], "#FF42B3");
    }

    #[test]
    fn unreadable_requests_get_no_reply() {
        assert!(ask(json!({ "palette": palette(), "action": { "from": "#0EB" } })).is_some());
        assert!(ask(json!({ "palette": palette(), "action": { "from": "#0EBE1" } })).is_none());
        assert!(answer(b"{").is_none());
    }
}

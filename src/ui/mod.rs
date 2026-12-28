//! Interface GPUI.
//!
//! `Workspace` détient tout l'état ; les autres vues affichent ce qu'il leur
//! donne et lui renvoient des évènements.

mod about_dialog;
pub mod assets;
mod color_field;
mod controls;
mod curve;
mod export_dialog;
mod help_dialog;
mod library_dialog;
mod news_dialog;
mod palette_bar;
mod ramp;
mod swatch;
mod texts;
mod theme;
mod title_bar;
mod toast;
mod update_button;
mod workspace;

pub use export_dialog::DesignApps;
pub use texts::{Language, texts};
pub use workspace::Workspace;

use gpui_kit::{App, KeyBinding, actions};

actions!(
    colorsteps,
    [
        About, Quit, Save, MyColors, Undo, Redo, Copy, Keep, ToggleLock, Swap, Help, Deselect
    ]
);

/// Contexte clavier de la fenêtre.
const CONTEXT: &str = "ColorSteps";
/// Les raccourcis d'une seule lettre se taisent pendant la saisie.
const OUTSIDE_INPUT: &str = "ColorSteps && !Input";

/// À appeler après `gpui_kit::init`, avant d'ouvrir la fenêtre.
pub fn init(language: Language, cx: &mut App) {
    cx.set_global(language);
    cx.set_global(DesignApps::of_this_computer());
    // Les composants de la bibliothèque ont leurs propres textes.
    gpui_kit::component::set_locale(language.code());
    theme::apply(cx);
    let outside = Some(OUTSIDE_INPUT);
    let (quit, save, my_colors, undo, redo) = if cfg!(target_os = "macos") {
        ("cmd-q", "cmd-s", "cmd-o", "cmd-z", "cmd-shift-z")
    } else {
        ("ctrl-q", "ctrl-s", "ctrl-o", "ctrl-z", "ctrl-shift-z")
    };
    cx.bind_keys([
        KeyBinding::new(quit, Quit, None),
        KeyBinding::new(save, Save, Some(CONTEXT)),
        KeyBinding::new(my_colors, MyColors, Some(CONTEXT)),
        KeyBinding::new(undo, Undo, outside),
        KeyBinding::new(redo, Redo, outside),
        KeyBinding::new("ctrl-y", Redo, outside),
        KeyBinding::new("c", Copy, outside),
        KeyBinding::new("a", Keep, outside),
        KeyBinding::new("l", ToggleLock, outside),
        KeyBinding::new("x", Swap, outside),
        KeyBinding::new("?", Help, outside),
        KeyBinding::new("shift-?", Help, outside),
        KeyBinding::new("f1", Help, Some(CONTEXT)),
        KeyBinding::new("?", Help, Some(help_dialog::CONTEXT)),
        KeyBinding::new("shift-?", Help, Some(help_dialog::CONTEXT)),
        KeyBinding::new("f1", Help, Some(help_dialog::CONTEXT)),
        KeyBinding::new("escape", Deselect, outside),
        KeyBinding::new(undo, Undo, Some(library_dialog::OUTSIDE_INPUT)),
    ]);
    cx.on_action(|_: &Quit, cx| cx.quit());
}

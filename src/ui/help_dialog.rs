//! Liste des raccourcis clavier.

use super::{Help, texts};
use gpui_kit::{
    App, InteractiveElement, IntoElement, Keystroke, ParentElement, Styled, TestSupportExt, Window,
    component::{WindowExt, h_flex, kbd::Kbd, v_flex},
    div, px,
};
use std::cell::Cell;

/// Contexte clavier de l'aide : la touche qui l'ouvre la referme.
pub const CONTEXT: &str = "ColorStepsHelp";

pub fn open(window: &mut Window, cx: &mut App) {
    let focus = cx.focus_handle();
    let opening = Cell::new(true);
    window.open_dialog(cx, move |dialog, window, cx| {
        if opening.replace(false) {
            focus.focus(window, cx);
        }
        dialog.title(texts(cx).shortcuts).w(px(420.)).child(
            shortcuts(cx)
                .track_focus(&focus)
                .key_context(CONTEXT)
                .on_action(|_: &Help, window, cx| window.close_dialog(cx)),
        )
    });
}

fn shortcuts(cx: &App) -> impl InteractiveElement + ParentElement + IntoElement + use<> {
    let key = |source: &str| {
        Keystroke::parse_with_os(source, cx.platform_info().os)
            .map(Kbd::new)
            .unwrap_or_else(|_| Kbd::label(source.to_owned()))
    };
    let texts = texts(cx);
    let rows = [
        (texts.change_band, vec![Kbd::label("↑"), Kbd::label("↓")]),
        (
            texts.copy_code,
            vec![Kbd::label(texts.enter_key), Kbd::label("C")],
        ),
        (texts.add_to_palette, vec![Kbd::label("A")]),
        (texts.lock_step, vec![Kbd::label("L")]),
        (texts.swap, vec![Kbd::label("X")]),
        (texts.save_gradient, vec![key("secondary-s")]),
        (texts.my_colors, vec![key("secondary-o")]),
        (texts.undo, vec![key("secondary-z")]),
        (texts.redo, vec![key("secondary-shift-z")]),
        (texts.deselect, vec![Kbd::label(texts.escape_key)]),
        (texts.show_help, vec![Kbd::label("?"), Kbd::label("F1")]),
    ];
    v_flex()
        .id("shortcuts")
        .test_support()
        .gap_3()
        .py_2()
        .children(rows.map(|(label, keys)| {
            h_flex()
                .justify_between()
                .text_sm()
                .child(div().child(label))
                .child(h_flex().gap_1().children(keys))
        }))
}

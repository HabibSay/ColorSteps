//! Liste des raccourcis clavier.

use gpui_kit::{
    App, IntoElement, Keystroke, ParentElement, Styled, Window,
    component::{WindowExt, h_flex, kbd::Kbd, v_flex},
    div, px,
};

pub fn open(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, _, cx| {
        dialog
            .title("Raccourcis clavier")
            .w(px(420.))
            .child(shortcuts(cx))
    });
}

fn shortcuts(cx: &App) -> impl IntoElement + use<> {
    let key = |source: &str| {
        Keystroke::parse_with_os(source, cx.platform_info().os)
            .map(Kbd::new)
            .unwrap_or_else(|_| Kbd::label(source.to_owned()))
    };
    let rows = [
        ("Changer de bande", vec![Kbd::label("↑"), Kbd::label("↓")]),
        (
            "Copier le code",
            vec![Kbd::label("Entrée"), Kbd::label("C")],
        ),
        ("Verrouiller l'étape", vec![Kbd::label("L")]),
        ("Inverser les couleurs", vec![Kbd::label("X")]),
        ("Annuler", vec![key("secondary-z")]),
        ("Rétablir", vec![key("secondary-shift-z")]),
        ("Désélectionner ou fermer", vec![Kbd::label("Échap")]),
        (
            "Afficher cette aide",
            vec![Kbd::label("?"), Kbd::label("F1")],
        ),
    ];
    v_flex().gap_3().py_2().children(rows.map(|(label, keys)| {
        h_flex()
            .justify_between()
            .text_sm()
            .child(div().child(label))
            .child(h_flex().gap_1().children(keys))
    }))
}

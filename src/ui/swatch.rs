//! Pastille de couleur cliquable.

use super::theme::paint;
use crate::color::Rgb;
use gpui_kit::{
    App, ElementId, Hsla, Styled,
    component::{
        ActiveTheme,
        button::{Button, ButtonCustomVariant, ButtonVariants},
    },
};

pub fn swatch(id: impl Into<ElementId>, color: Rgb, cx: &App) -> Button {
    let fill = Hsla::from(paint(color));
    Button::new(id)
        .custom(
            ButtonCustomVariant::new(cx)
                .color(fill)
                .hover(fill)
                .active(fill),
        )
        // La variante seule n'affiche qu'une teinte à 20 %.
        .bg(fill)
        .border_1()
        .border_color(cx.theme().foreground.opacity(0.25))
}

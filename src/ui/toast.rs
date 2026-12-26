//! Message bref en bas du dégradé, par-dessus les fenêtres ouvertes.

use super::theme::paint;
use crate::color::{Rgb, ink};
use gpui_kit::{
    Animation, AnimationExt, App, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, TestSupportExt, Window,
    assets::IconName,
    base::TOP_PRIORITY,
    component::{ActiveTheme, Icon, h_flex},
    deferred, div, ease_out_quint,
    prelude::*,
    px,
};
use std::time::Duration;

const ENTER: Duration = Duration::from_millis(200);

#[derive(Clone, IntoElement)]
pub struct Toast {
    pub text: SharedString,
    /// La couleur copiée, montrée avec une coche.
    pub swatch: Option<Rgb>,
    /// Change d'un message au suivant, pour que chacun refasse son entrée.
    pub number: usize,
}

impl Toast {
    /// Temps de lecture : deux secondes et demie, davantage pour une phrase.
    pub fn duration(&self) -> Duration {
        Duration::from_millis(2500 + 40 * self.text.chars().count().saturating_sub(20) as u64)
    }
}

impl RenderOnce for Toast {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let edge = theme.background.opacity(0.25);
        let toast = h_flex()
            .id("toast")
            .test_support()
            .role(Role::Status)
            .aria_label(self.text.clone())
            .relative()
            .max_w(px(480.))
            .min_h(px(52.))
            .gap_3()
            .px_4()
            .py_2()
            .rounded(theme.radius_lg)
            .border_1()
            .border_color(edge)
            // Clair quand tout le reste est sombre : on le voit sans le chercher.
            .bg(theme.foreground)
            .text_color(theme.background)
            .text_base()
            .font_weight(FontWeight::SEMIBOLD)
            .shadow_xl()
            .when_some(self.swatch, |this, color| {
                this.child(
                    h_flex()
                        .size(px(30.))
                        .flex_none()
                        .justify_center()
                        .rounded(theme.radius)
                        .border_1()
                        .border_color(edge)
                        .bg(paint(color))
                        .text_color(paint(ink(color)))
                        .child(Icon::new(IconName::Check)),
                )
            })
            .child(div().min_w_0().child(self.text))
            .with_animation(
                ("toast-enter", self.number),
                Animation::new(ENTER).with_easing(ease_out_quint()),
                |this, shown| this.opacity(shown).top(px(20. * (1. - shown))),
            );
        deferred(
            h_flex()
                .absolute()
                .left_0()
                .right_0()
                .bottom_6()
                .px_4()
                .justify_center()
                .child(toast),
        )
        .with_priority(TOP_PRIORITY)
    }
}

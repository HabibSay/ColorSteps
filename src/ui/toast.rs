//! Message bref en bas à droite du dégradé.

use super::theme::paint;
use crate::color::Rgb;
use gpui_kit::{
    App, IntoElement, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement,
    Styled, TestSupportExt, Window,
    component::{ActiveTheme, h_flex},
    div,
    prelude::*,
    px,
};
use std::time::Duration;

#[derive(Clone, IntoElement)]
pub struct Toast {
    pub text: SharedString,
    pub swatch: Option<Rgb>,
}

impl Toast {
    /// Temps de lecture : deux secondes, davantage pour une phrase.
    pub fn duration(&self) -> Duration {
        Duration::from_millis(2000 + 40 * self.text.chars().count().saturating_sub(20) as u64)
    }
}

impl RenderOnce for Toast {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        h_flex()
            .id("toast")
            .test_support()
            .role(Role::Status)
            .aria_label(self.text.clone())
            .absolute()
            .right_4()
            .bottom_4()
            .max_w(px(380.))
            .gap_2p5()
            .px_3()
            .py_2()
            .rounded(theme.radius_lg)
            .border_1()
            .border_color(theme.border)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .text_sm()
            .shadow_lg()
            .when_some(self.swatch, |this, color| {
                this.child(div().size_4().flex_none().rounded_sm().bg(paint(color)))
            })
            .child(div().min_w_0().child(self.text))
    }
}

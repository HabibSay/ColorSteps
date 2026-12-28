//! Barre de titre : panneau, annulation, aide et boutons de fenêtre.

use super::{
    About, Help, MyColors, Redo, Undo, Workspace, library_dialog::Tab, texts, theme::Display,
};
use gpui_kit::{
    Context, IntoElement, MouseButton, ParentElement, Styled, TestSupportExt,
    assets::IconName,
    component::{
        ActiveTheme, Disableable, Sizable, TitleBar,
        button::{Button, ButtonVariants},
        h_flex,
    },
    div,
    prelude::*,
    px,
};

impl Workspace {
    pub(super) fn title_bar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let texts = texts(cx);
        let button = |id: &'static str, icon: IconName| Button::new(id).ghost().small().icon(icon);
        TitleBar::new().child(
            h_flex()
                .flex_1()
                .justify_between()
                .pr_2()
                .child(
                    group()
                        .child(
                            button(
                                "toggle-panel",
                                if self.panel_open {
                                    IconName::PanelLeftClose
                                } else {
                                    IconName::PanelLeftOpen
                                },
                            )
                            .tooltip(if self.panel_open {
                                texts.hide_panel
                            } else {
                                texts.show_panel
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_panel(cx))),
                        )
                        .child(div().display().text_sm().child("ColorSteps"))
                        .child(
                            button("my-colors", IconName::SwatchBook)
                                .ml_2()
                                .label(texts.my_colors)
                                .tooltip_with_action(texts.my_colors, &MyColors, None)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.my_colors(&MyColors, window, cx);
                                })),
                        )
                        .children(self.entry_label(Tab::Gradients, cx).map(|name| {
                            div()
                                .id("open-gradient")
                                .test_support()
                                .aria_label(name.clone())
                                .max_w(px(220.))
                                .truncate()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child(name)
                        })),
                )
                .child(
                    group()
                        .children(self.update_button("update", cx))
                        .child(
                            button("undo", IconName::Undo2)
                                .tooltip_with_action(texts.undo, &Undo, None)
                                .disabled(!self.history.can_undo())
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.undo(&Undo, window, cx);
                                })),
                        )
                        .child(
                            button("redo", IconName::Redo2)
                                .tooltip_with_action(texts.redo, &Redo, None)
                                .disabled(!self.history.can_redo())
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.redo(&Redo, window, cx);
                                })),
                        )
                        .child(
                            button("support", IconName::Heart)
                                .tooltip(texts.support)
                                .on_click(|_, _, cx| cx.open_url(texts.support_url)),
                        )
                        .child(
                            button("help", IconName::CircleQuestionMark)
                                .tooltip_with_action(texts.shortcuts, &Help, None)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.help(&Help, window, cx);
                                })),
                        )
                        .child(
                            button("about", IconName::Info)
                                .tooltip(texts.about)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.about(&About, window, cx);
                                })),
                        ),
                ),
        )
    }
}

/// Boutons sur lesquels un clic ne déplace pas la fenêtre.
fn group() -> gpui_kit::Div {
    h_flex()
        .gap_1()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

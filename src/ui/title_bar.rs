//! Barre de titre : panneau, annulation, aide et boutons de fenêtre.

use super::{Help, Redo, Undo, Workspace, theme::Display};
use gpui_kit::{
    Context, IntoElement, MouseButton, ParentElement, Styled,
    assets::IconName,
    component::{
        Disableable, Sizable, TitleBar,
        button::{Button, ButtonVariants},
        h_flex,
    },
    div,
    prelude::*,
};

/// Le README plutôt qu'une plateforme de dons : on peut en changer sans
/// rendre faux le lien des versions déjà installées.
const SUPPORT_URL: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "#soutenir-le-projet");

impl Workspace {
    pub(super) fn title_bar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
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
                                "Masquer les réglages"
                            } else {
                                "Afficher les réglages"
                            })
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_panel(cx))),
                        )
                        .child(div().display().text_sm().child("ColorSteps")),
                )
                .child(
                    group()
                        .child(
                            button("undo", IconName::Undo2)
                                .tooltip_with_action("Annuler", &Undo, None)
                                .disabled(!self.history.can_undo())
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.undo(&Undo, window, cx);
                                })),
                        )
                        .child(
                            button("redo", IconName::Redo2)
                                .tooltip_with_action("Rétablir", &Redo, None)
                                .disabled(!self.history.can_redo())
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.redo(&Redo, window, cx);
                                })),
                        )
                        .child(
                            button("support", IconName::Heart)
                                .tooltip("Soutenir ColorSteps")
                                .on_click(|_, _, cx| cx.open_url(SUPPORT_URL)),
                        )
                        .child(
                            button("help", IconName::CircleQuestionMark)
                                .tooltip_with_action("Raccourcis clavier", &Help, None)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.help(&Help, window, cx);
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

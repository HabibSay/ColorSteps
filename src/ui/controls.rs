//! Panneau de réglages.

use super::{Swap, Workspace, curve::curve, swatch::swatch, theme::Display};
use crate::color::{Easing, Format, Harmony, Mode};
use gpui_kit::{
    App, Context, ElementId, IntoElement, ParentElement, SharedString, Styled, TestSupportExt,
    Window,
    assets::IconName,
    component::{
        ActiveTheme, Sizable,
        button::{Button, ButtonVariants, Toggle, ToggleGroup, ToggleVariants},
        h_flex,
        slider::Slider,
        v_flex,
    },
    div,
    prelude::*,
    px,
};

/// Largeur du panneau.
pub const PANEL_WIDTH: f32 = 304.;

impl Workspace {
    pub(super) fn controls(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let border = cx.theme().border;
        v_flex()
            .id("controls")
            .test_support()
            .w(px(PANEL_WIDTH))
            .h_full()
            .flex_none()
            .border_r_1()
            .border_color(border)
            .child(
                v_flex()
                    .id("controls-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .gap_5()
                    .child(self.ends(cx))
                    .child(self.steps(cx))
                    .child(section("Interpolation", cx).child(segmented(
                        "mode",
                        Mode::ALL.map(|mode| (mode, mode.label())),
                        self.palette.mode,
                        cx,
                        cx.listener(|this, mode: &Mode, window, cx| {
                            let mode = *mode;
                            this.edit(None, window, cx, |palette| palette.mode = mode);
                        }),
                    )))
                    .child(self.easings(cx))
                    .child(section("Format des codes", cx).child(segmented(
                        "format",
                        Format::ALL.map(|format| (format, format.label())),
                        self.format,
                        cx,
                        cx.listener(|this, format: &Format, window, cx| {
                            this.set_format(*format, window, cx);
                        }),
                    )))
                    .child(self.harmonies(cx)),
            )
            .child(
                div().p_4().border_t_1().border_color(border).child(
                    Button::new("export")
                        .primary()
                        .w_full()
                        .label("Exporter")
                        .on_click(cx.listener(|this, _, window, cx| this.export(window, cx))),
                ),
            )
    }

    fn ends(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        h_flex()
            .gap_1()
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .child(self.from.clone())
                    .child(self.to.clone()),
            )
            .child(
                Button::new("swap")
                    .ghost()
                    .small()
                    .icon(IconName::ArrowDownUp)
                    .tooltip_with_action("Inverser les couleurs", &Swap, None)
                    .on_click(cx.listener(|this, _, window, cx| this.swap(&Swap, window, cx))),
            )
    }

    fn steps(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .items_end()
                    .justify_between()
                    .child(label("Étapes", cx))
                    .child(
                        div()
                            .display()
                            .text_size(px(28.))
                            .line_height(px(28.))
                            .child(self.palette.steps().to_string()),
                    ),
            )
            .child(Slider::new(&self.steps).accessibility_label("Nombre d'étapes"))
    }

    fn easings(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let selected = self.palette.easing;
        let (active, idle) = (cx.theme().foreground, cx.theme().muted_foreground);
        section("Progression", cx).child(
            ToggleGroup::new("easing")
                .single()
                .outline()
                .accessibility_label("Progression")
                .w_full()
                .children(Easing::ALL.map(|easing| {
                    let checked = easing == selected;
                    Toggle::new(ElementId::Name(easing.id().into()))
                        .checked(checked)
                        .tooltip(easing.label())
                        .flex_1()
                        .h(px(48.))
                        .p(px(11.))
                        .child(curve(easing, if checked { active } else { idle }))
                }))
                .on_click(cx.listener(move |this, checks: &Vec<bool>, window, cx| {
                    if let Some(easing) = pressed(&Easing::ALL, checks) {
                        this.edit(None, window, cx, |palette| palette.easing = easing);
                    }
                })),
        )
    }

    fn harmonies(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let base = self.palette.from;
        let this = cx.weak_entity();
        section("Harmonies", cx).child(v_flex().gap_1p5().children(Harmony::ALL.map(|harmony| {
            let this = this.clone();
            h_flex()
                .justify_between()
                .child(div().text_sm().child(harmony.label()))
                .child(
                    h_flex()
                        .gap_1p5()
                        .children(harmony.of(base).into_iter().enumerate().map(|(i, color)| {
                            let this = this.clone();
                            swatch(
                                SharedString::from(format!("{}-{i}", harmony.label())),
                                color,
                                cx,
                            )
                            .xsmall()
                            .w(px(28.))
                            .tooltip(color.hex())
                            .on_click(move |_, window, cx| {
                                _ = this.update(cx, |this, cx| {
                                    this.edit(None, window, cx, |palette| palette.to = color);
                                });
                            })
                        })),
                )
        })))
    }
}

fn label(text: &'static str, cx: &App) -> gpui_kit::Div {
    div()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(text)
}

fn section(title: &'static str, cx: &App) -> gpui_kit::Div {
    v_flex().gap_2().child(label(title, cx))
}

/// Choix exclusif dont toutes les options sont visibles.
pub(super) fn segmented<T, F, const N: usize>(
    id: &'static str,
    options: [(T, &'static str); N],
    selected: T,
    cx: &App,
    on_select: F,
) -> impl IntoElement + use<T, F, N>
where
    T: Copy + PartialEq + 'static,
    F: Fn(&T, &mut Window, &mut App) + 'static,
{
    let idle = cx.theme().muted_foreground;
    ToggleGroup::new(id)
        .single()
        .segmented()
        .outline()
        .small()
        .w_full()
        .children(options.map(|(value, label)| {
            let checked = value == selected;
            Toggle::new(ElementId::Name(label.into()))
                .label(label)
                .checked(checked)
                .flex_1()
                .when(!checked, |this| this.text_color(idle))
        }))
        .on_click(move |checks, window, cx| {
            if let Some(value) = pressed(&options.map(|(value, _)| value), checks) {
                on_select(&value, window, cx);
            }
        })
}

/// L'option cochée. `None` quand on reclique sur la sélection : elle reste.
fn pressed<T: Copy>(values: &[T], checks: &[bool]) -> Option<T> {
    let index = checks.iter().position(|checked| *checked)?;
    values.get(index).copied()
}

//! La palette, sous le dégradé : elle reste là quand on passe à un autre.

use super::{Workspace, library_dialog::Tab, swatch::swatch, texts, theme::paint, workspace::Dial};
use crate::{color::Rgb, swatches::Swatch};
use gpui_kit::{
    Anchor, App, AppContext, ClipboardItem, Context, Entity, InteractiveElement, IntoElement,
    ParentElement, Render, SharedString, Styled, Subscription, TestSupportExt, Window,
    assets::IconName,
    component::{
        ActiveTheme, Disableable, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        input::{Input, InputEvent, InputState},
        popover::Popover,
        v_flex,
    },
    div,
    prelude::*,
    px,
};

/// Hauteur de la barre.
pub const BAR_HEIGHT: f32 = 52.;

/// La couleur dont la bulle est ouverte.
pub(super) struct Editing {
    color: Rgb,
    name: Entity<InputState>,
    _events: Subscription,
}

/// La couleur que l'on fait glisser vers une autre place.
#[derive(Clone)]
struct Dragged(Rgb);

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size(px(28.))
            .rounded(px(6.))
            .bg(paint(self.0))
            .shadow_md()
    }
}

impl Workspace {
    /// Vide et sans nom, la palette ne prend pas de place.
    pub(super) fn has_palette(&self, cx: &App) -> bool {
        !self.swatches.is_empty() || self.entry_label(Tab::Palettes, cx).is_some()
    }

    pub(super) fn palette_bar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let texts = texts(cx);
        let name = self.entry_label(Tab::Palettes, cx);
        let saved = name.is_some();
        let label = name.unwrap_or(texts.palette.into());
        let button = |id: &'static str, icon: IconName, tooltip| {
            Button::new(id).ghost().small().icon(icon).tooltip(tooltip)
        };
        h_flex()
            .id("palette")
            .test_support()
            .h(px(BAR_HEIGHT))
            .flex_none()
            .px_4()
            .gap_3()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(
                div()
                    .id("palette-name")
                    .test_support()
                    .aria_label(label.clone())
                    .max_w(px(150.))
                    .truncate()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(label),
            )
            .child(
                h_flex()
                    .id("swatches")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap_1p5()
                    .overflow_x_scroll()
                    .track_scroll(&self.swatches_scroll)
                    .children(
                        self.swatches
                            .all()
                            .iter()
                            .enumerate()
                            .map(|(place, kept)| self.palette_swatch(place, kept, cx)),
                    ),
            )
            .child(
                h_flex()
                    .flex_none()
                    .child(
                        button("palette-save", IconName::Save, texts.save_palette)
                            .disabled(self.swatches.is_empty())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.save_palette(window, cx);
                            })),
                    )
                    .child(
                        button("palette-export", IconName::FileDown, texts.export_palette)
                            .disabled(self.swatches.is_empty())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.export_palette(window, cx);
                            })),
                    )
                    .child(
                        button(
                            "palette-close",
                            IconName::Close,
                            // Celle qui a un nom reste dans « Mes couleurs ».
                            if saved {
                                texts.close_palette
                            } else {
                                texts.empty_palette
                            },
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.change(None, window, cx, |this| {
                                this.swatches = Default::default();
                                this.swatches_id = None;
                            });
                        })),
                    ),
            )
    }

    fn palette_swatch(
        &self,
        place: usize,
        kept: &Swatch,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let color = kept.color;
        // Repérés par la couleur et non par la place, la bulle et le clavier la
        // suivent quand elle se déplace.
        let id = u32::from_be_bytes([0, color.r, color.g, color.b]);
        let code = self.format.write(color);
        let tooltip = if kept.name.is_empty() {
            code
        } else {
            format!("{} {code}", kept.name)
        };
        let this = cx.entity();
        let content = cx.entity();
        div()
            .id(("palette-place", id))
            .flex_none()
            .rounded(px(6.))
            .on_drag(Dragged(color), |dragged, _, _, cx| {
                cx.new(|_| dragged.clone())
            })
            .drag_over::<Dragged>(|style, _, _, _| style.opacity(0.5))
            .on_drop(cx.listener(move |this, dragged: &Dragged, window, cx| {
                this.move_swatch(dragged.0, place, window, cx);
            }))
            .child(
                Popover::new(("palette-popover", id))
                    .anchor(Anchor::BottomLeft)
                    .open(self.editing_name(color).is_some())
                    .on_open_change(move |open, window, cx| {
                        this.update(cx, |this, cx| {
                            if *open {
                                this.edit_swatch(color, window, cx);
                            } else if this.editing_name(color).is_some() {
                                this.editing = None;
                                cx.notify();
                            }
                        });
                    })
                    .trigger(
                        swatch(("palette-swatch", id), color, cx)
                            .size(px(28.))
                            .accessibility_label(tooltip.clone())
                            .tooltip(tooltip),
                    )
                    .content(move |_, _, cx| {
                        content.update(cx, |this, cx| this.swatch_editor(color, cx))
                    }),
            )
    }

    /// Le champ du nom, si la bulle de cette couleur est ouverte.
    fn editing_name(&self, color: Rgb) -> Option<&Entity<InputState>> {
        let editing = self.editing.as_ref()?;
        (editing.color == color).then_some(&editing.name)
    }

    fn edit_swatch(&mut self, color: Rgb, window: &mut Window, cx: &mut Context<Self>) {
        let Some(place) = self.swatches.place(color) else {
            return;
        };
        let name = self.swatches.all()[place].name.clone();
        let name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(texts(cx).color_name_example)
                .default_value(name)
        });
        let _events =
            cx.subscribe_in(
                &name,
                window,
                move |this, name, event, window, cx| match event {
                    InputEvent::Change => {
                        let name = name.read(cx).value();
                        this.change(Some(Dial::Name(color)), window, cx, |this| {
                            this.swatches.rename(color, &name);
                        });
                    }
                    InputEvent::PressEnter { .. } => {
                        this.editing = None;
                        cx.notify();
                    }
                    _ => {}
                },
            );
        self.editing = Some(Editing {
            color,
            name,
            _events,
        });
        cx.notify();
    }

    fn move_swatch(&mut self, color: Rgb, to: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.change(None, window, cx, |this| this.swatches.shift(color, to));
        self.swatches_scroll.scroll_to_item(to);
    }

    /// Ce que l'on peut faire d'une couleur de la palette.
    fn swatch_editor(&self, color: Rgb, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let texts = texts(cx);
        let (Some(name), Some(place)) = (self.editing_name(color), self.swatches.place(color))
        else {
            return div().into_any_element();
        };
        let code = SharedString::from(self.format.write(color));
        let last = self.swatches.all().len() - 1;
        let tool = |id: &'static str, icon: IconName, tooltip| {
            Button::new(id).ghost().small().icon(icon).tooltip(tooltip)
        };
        let as_end = |id: &'static str, label: &'static str, dial: Dial| {
            Button::new(id)
                .small()
                .flex_1()
                .label(label)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.editing = None;
                    this.edit(None, window, cx, |palette| match dial {
                        Dial::To => palette.to = color,
                        _ => palette.from = color,
                    });
                    cx.notify();
                }))
        };
        v_flex()
            .w(px(232.))
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .text_sm()
                    .child(div().min_w_0().truncate().child(code.clone()))
                    .child(
                        tool("palette-copy", IconName::Copy, texts.copy_code).on_click(
                            cx.listener(move |this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(code.to_string()));
                                let text = (texts.code_copied)(&code);
                                this.say(text.into(), Some(color), cx);
                            }),
                        ),
                    ),
            )
            .child(
                Input::new(name)
                    .id("palette-color-name")
                    .aria_label(texts.color_name)
                    .small(),
            )
            .child(
                v_flex()
                    .gap_1p5()
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(texts.use_as),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .child(as_end("palette-from", texts.first_color, Dial::From))
                            .child(as_end("palette-to", texts.second_color, Dial::To)),
                    ),
            )
            .child(
                h_flex()
                    .child(
                        tool("palette-left", IconName::ArrowLeft, texts.move_left)
                            .disabled(place == 0)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.move_swatch(color, place - 1, window, cx);
                            })),
                    )
                    .child(
                        tool("palette-right", IconName::ArrowRight, texts.move_right)
                            .disabled(place == last)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.move_swatch(color, place + 1, window, cx);
                            })),
                    )
                    .child(div().flex_1())
                    .child(
                        tool("palette-remove", IconName::Trash, texts.remove_color).on_click(
                            cx.listener(move |this, _, window, cx| {
                                this.editing = None;
                                this.change(None, window, cx, |this| {
                                    this.swatches.toggle(color);
                                });
                            }),
                        ),
                    ),
            )
            .into_any_element()
    }
}

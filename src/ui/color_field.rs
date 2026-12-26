//! Choix d'une couleur : nuancier, saisie, hasard et pipette.

use super::{
    swatch::swatch,
    theme::{DANGER_TEXT, paint},
};
use crate::{
    color::{self, Hsv, Rgb},
    picker,
};
use gpui_kit::{
    Anchor, App, AppContext, Bounds, Context, Entity, EventEmitter, Hsla, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    Point, Render, SharedString, Styled, Subscription, TestSupportExt, Window,
    assets::IconName,
    canvas,
    component::{
        ActiveTheme, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        input::{Input, InputEvent, InputState},
        popover::Popover,
        v_flex,
    },
    deferred, div, linear_color_stop, linear_gradient,
    prelude::*,
    px, relative, rgb,
};
use std::{cell::Cell, rc::Rc};

pub enum FieldEvent {
    /// `live` pendant un glissement ou une frappe : la suite arrive bientôt.
    Change {
        color: Rgb,
        live: bool,
    },
    Failed(SharedString),
}

/// Disposition du champ.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// Une ligne, le nuancier s'ouvre au clic sur la pastille.
    Row,
    /// Nuancier toujours visible, pour une bulle.
    Open,
}

/// Les deux surfaces du nuancier où l'on glisse.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Surface {
    Shade,
    Hue,
}

type Area = Rc<Cell<Bounds<Pixels>>>;

pub struct ColorField {
    id: &'static str,
    label: SharedString,
    layout: Layout,
    color: Rgb,
    hsv: Hsv,
    input: Entity<InputState>,
    invalid: bool,
    open: bool,
    picking: bool,
    dragging: Option<Surface>,
    shade: Area,
    hue: Area,
    _input_events: Subscription,
}

impl EventEmitter<FieldEvent> for ColorField {}

impl ColorField {
    pub fn new(
        id: &'static str,
        label: &'static str,
        layout: Layout,
        color: Rgb,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("#0EBEFF")
                .default_value(color.hex())
        });
        let _input_events = cx.subscribe_in(&input, window, Self::on_input);
        Self {
            id,
            label: label.into(),
            layout,
            color,
            hsv: Hsv::following(
                color,
                Hsv {
                    h: 0.,
                    s: 0.,
                    v: 0.,
                },
            ),
            input,
            invalid: false,
            open: false,
            picking: false,
            dragging: None,
            shade: Area::default(),
            hue: Area::default(),
            _input_events,
        }
    }

    /// Affiche une couleur décidée ailleurs, sans émettre d'évènement.
    pub fn show(&mut self, color: Rgb, window: &mut Window, cx: &mut Context<Self>) {
        if color != self.color {
            self.color = color;
            self.hsv = Hsv::following(color, self.hsv);
            self.write_text(window, cx);
        }
    }

    fn write_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.invalid = false;
        let text = self.color.hex();
        self.input
            .update(cx, |input, cx| input.set_value(text, window, cx));
        cx.notify();
    }

    fn choose(&mut self, color: Rgb, live: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.show(color, window, cx);
        cx.emit(FieldEvent::Change { color, live });
    }

    fn on_input(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let parsed = color::parse(&input.read(cx).value());
                self.invalid = parsed.is_none();
                // Le texte reste celui qu'on tape : on ne le réécrit qu'en sortant.
                if let Some(color) = parsed.filter(|color| *color != self.color) {
                    self.color = color;
                    self.hsv = Hsv::following(color, self.hsv);
                    cx.emit(FieldEvent::Change { color, live: true });
                }
                cx.notify();
            }
            InputEvent::PressEnter { .. } | InputEvent::Blur => self.write_text(window, cx),
            InputEvent::Focus => {}
        }
    }

    fn pick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.picking {
            return;
        }
        self.picking = true;
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let picked = picker::pick().await;
            _ = this.update_in(cx, |this, window, cx| {
                this.picking = false;
                cx.notify();
                match picked {
                    Ok(Some(color)) => this.choose(color, false, window, cx),
                    Ok(None) => {}
                    Err(error) => {
                        eprintln!("pipette : {error:#}");
                        cx.emit(FieldEvent::Failed(
                            "La pipette n'est pas disponible sur ce système.".into(),
                        ));
                    }
                }
            });
        })
        .detach();
    }

    fn drag_to(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(surface) = self.dragging else { return };
        let area = match surface {
            Surface::Shade => self.shade.get(),
            Surface::Hue => self.hue.get(),
        };
        let x = f64::from((at.x - area.left()) / area.size.width).clamp(0., 1.);
        let y = f64::from((at.y - area.top()) / area.size.height).clamp(0., 1.);
        match surface {
            Surface::Shade => (self.hsv.s, self.hsv.v) = (x, 1. - y),
            Surface::Hue => self.hsv.h = x * 360.,
        }
        let color = Rgb::from(self.hsv);
        if color == self.color {
            // La teinte d'un gris bouge sans changer la couleur.
            cx.notify();
            return;
        }
        self.color = color;
        self.write_text(window, cx);
        cx.emit(FieldEvent::Change { color, live: true });
    }

    /// Surface où l'on peut cliquer puis glisser, même en débordant.
    fn surface(
        &self,
        surface: Surface,
        cx: &mut Context<Self>,
    ) -> impl InteractiveElement + ParentElement + Styled + IntoElement + use<> {
        let area = match surface {
            Surface::Shade => self.shade.clone(),
            Surface::Hue => self.hue.clone(),
        };
        let this = cx.weak_entity();
        let dragging = self.dragging == Some(surface);
        div()
            .id(match surface {
                Surface::Shade => "shade",
                Surface::Hue => "hue",
            })
            .test_support()
            .relative()
            .w_full()
            .cursor_crosshair()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    this.dragging = Some(surface);
                    this.drag_to(event.position, window, cx);
                    cx.notify();
                }),
            )
            .child(
                canvas(
                    move |bounds, _, _| area.set(bounds),
                    move |_, (), window, _| {
                        if !dragging {
                            return;
                        }
                        let moved = this.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, _, window, cx| {
                            _ = moved.update(cx, |this, cx| {
                                // Le relâchement a pu nous échapper, nuancier fermé.
                                if event.dragging() {
                                    this.drag_to(event.position, window, cx);
                                } else {
                                    this.dragging = None;
                                    cx.notify();
                                }
                            });
                        });
                        window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                            _ = this.update(cx, |this, cx| {
                                this.dragging = None;
                                cx.notify();
                            });
                        });
                    },
                )
                .absolute()
                .size_full(),
            )
    }

    fn color_area(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let pure = paint(Rgb::from(Hsv {
            s: 1.,
            v: 1.,
            ..self.hsv
        }));
        let clear = gpui_kit::black().opacity(0.);
        let sixth = |i: usize| {
            paint(Rgb::from(Hsv {
                h: i as f64 * 60.,
                s: 1.,
                v: 1.,
            }))
        };
        let thumb = |color: gpui_kit::Rgba| {
            div()
                .absolute()
                .size(px(16.))
                .ml(px(-8.))
                .rounded_full()
                .border_2()
                .border_color(gpui_kit::white())
                .bg(color)
                .shadow_md()
        };
        v_flex()
            .w(px(240.))
            .gap_3()
            .child(
                self.surface(Surface::Shade, cx)
                    .h(px(150.))
                    .rounded(px(6.))
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(gpui_kit::white(), 0.),
                        linear_color_stop(pure, 1.),
                    ))
                    .child(
                        div()
                            .absolute()
                            .size_full()
                            .rounded(px(6.))
                            .bg(linear_gradient(
                                180.,
                                linear_color_stop(clear, 0.),
                                linear_color_stop(gpui_kit::black(), 1.),
                            )),
                    )
                    .child(
                        thumb(paint(self.color))
                            .left(relative(self.hsv.s as f32))
                            .top(relative(1. - self.hsv.v as f32))
                            .mt(px(-8.)),
                    ),
            )
            .child(
                self.surface(Surface::Hue, cx)
                    .h(px(12.))
                    .child(h_flex().size_full().children((0..6).map(|i| {
                        div()
                            .flex_1()
                            .h_full()
                            .when(i == 0, |this| this.rounded_l(px(6.)))
                            .when(i == 5, |this| this.rounded_r(px(6.)))
                            .bg(linear_gradient(
                                90.,
                                linear_color_stop(sixth(i), 0.),
                                linear_color_stop(sixth(i + 1), 1.),
                            ))
                    })))
                    .child(
                        thumb(pure)
                            .left(relative((self.hsv.h / 360.) as f32))
                            .top(px(-2.)),
                    ),
            )
    }

    fn text_input(&self, cx: &App) -> impl IntoElement + use<> {
        let danger = Hsla::from(rgb(DANGER_TEXT));
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .child(
                Input::new(&self.input)
                    .id(SharedString::from(format!("{}-text", self.id)))
                    .aria_label(format!("Couleur {}", self.label))
                    .small()
                    .when(self.invalid, |this| this.border_color(danger)),
            )
            .when(self.invalid, |this| {
                this.child(deferred(
                    div()
                        .absolute()
                        .top(relative(1.))
                        .left_0()
                        .mt_1()
                        .px_2()
                        .py_1()
                        .rounded(cx.theme().radius)
                        .border_1()
                        .border_color(danger)
                        .bg(cx.theme().popover)
                        .text_xs()
                        .text_color(danger)
                        .whitespace_nowrap()
                        .child("Couleur non reconnue"),
                ))
            })
    }

    fn tools(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        h_flex()
            .flex_none()
            .child(
                Button::new(SharedString::from(format!("{}-random", self.id)))
                    .ghost()
                    .small()
                    .icon(IconName::Shuffle)
                    .tooltip("Couleur au hasard")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.choose(Rgb::random(), false, window, cx);
                    })),
            )
            .child(
                Button::new(SharedString::from(format!("{}-pick", self.id)))
                    .ghost()
                    .small()
                    .icon(IconName::Pipette)
                    .tooltip("Prélever à l'écran")
                    .loading(self.picking)
                    .on_click(cx.listener(|this, _, window, cx| this.pick(window, cx))),
            )
    }

    fn swatch_popover(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let this = cx.entity();
        let area = cx.entity();
        Popover::new(SharedString::from(format!("{}-popover", self.id)))
            .anchor(Anchor::TopLeft)
            .open(self.open)
            .on_open_change(move |open, _, cx| {
                this.update(cx, |this, cx| {
                    this.open = *open;
                    cx.notify();
                });
            })
            .trigger(
                swatch(
                    SharedString::from(format!("{}-swatch", self.id)),
                    self.color,
                    cx,
                )
                .small()
                .w(px(36.))
                .accessibility_label(format!("Nuancier, {}", self.label))
                .tooltip("Ouvrir le nuancier"),
            )
            .content(move |_, _, cx| area.update(cx, |this, cx| this.color_area(cx)))
    }
}

impl Render for ColorField {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.layout {
            Layout::Row => h_flex()
                .gap_1p5()
                .child(
                    div()
                        .w(px(34.))
                        .flex_none()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(self.label.clone()),
                )
                .child(self.swatch_popover(cx))
                .child(self.text_input(cx))
                .child(self.tools(cx)),
            Layout::Open => v_flex().gap_3().child(self.color_area(cx)).child(
                h_flex()
                    .gap_1p5()
                    .child(self.text_input(cx))
                    .child(self.tools(cx)),
            ),
        }
    }
}

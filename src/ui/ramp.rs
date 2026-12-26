//! Le dégradé : une bande par étape.

use super::{
    color_field::{ColorField, FieldEvent, Layout},
    texts,
    theme::{Display, paint},
};
use crate::{
    color::{Format, Rgb, contrast, ink},
    palette::{Step, StepKind},
};
use gpui_kit::{
    Anchor, App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, FontFeatures,
    FontWeight, Hsla, IntoElement, ParentElement, Render, Role, SharedString, Styled, Subscription,
    TestSupportExt, Window,
    assets::IconName,
    component::{
        Icon, Sizable, TITLE_BAR_HEIGHT,
        button::{Button, ButtonCustomVariant, ButtonVariants},
        h_flex,
        popover::Popover,
        tooltip::Tooltip,
        v_flex,
    },
    div,
    prelude::*,
    px,
};
use std::time::{Duration, Instant};

const FADE: Duration = Duration::from_millis(220);

pub enum RampEvent {
    Copy(usize),
    ToggleLock(usize),
    /// Ajouter la couleur à la palette, ou l'en retirer.
    Keep(usize),
    Edit {
        index: usize,
        color: Rgb,
        live: bool,
    },
    Failed(SharedString),
}

/// Transition depuis les couleurs affichées au moment du changement.
struct Fade {
    from: Vec<Rgb>,
    start: Instant,
}

pub struct Ramp {
    steps: Vec<Step>,
    format: Format,
    /// Place prise par le panneau et la palette, pour dimensionner les codes.
    pub inset: [f32; 2],
    /// Couleurs de la palette, repérées sur leurs bandes.
    kept: Vec<Rgb>,
    active: Option<usize>,
    editing: Option<usize>,
    editor: Entity<ColorField>,
    fade: Option<Fade>,
    focus: FocusHandle,
    _editor_events: Subscription,
}

impl EventEmitter<RampEvent> for Ramp {}

impl Focusable for Ramp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Ramp {
    pub fn new(
        steps: Vec<Step>,
        format: Format,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let editor = cx.new(|cx| {
            let name = texts(cx).step_color;
            ColorField::new("step", name, Layout::Open, Rgb::BLACK, window, cx)
        });
        let _editor_events = cx.subscribe(&editor, |this, _, event, cx| match event {
            FieldEvent::Change { color, live } => {
                if let Some(index) = this.editing {
                    cx.emit(RampEvent::Edit {
                        index,
                        color: *color,
                        live: *live,
                    });
                }
            }
            FieldEvent::Failed(text) => cx.emit(RampEvent::Failed(text.clone())),
        });
        Self {
            steps,
            format,
            inset: [0.; 2],
            kept: Vec::new(),
            active: None,
            editing: None,
            editor,
            fade: None,
            focus: cx.focus_handle(),
            _editor_events,
        }
    }

    pub fn active(&self) -> Option<usize> {
        self.active
    }

    /// Remplace le dégradé. `animate` seulement pour un changement ponctuel :
    /// pendant un glissement, les bandes suivent le geste sans retard.
    pub fn show(
        &mut self,
        steps: Vec<Step>,
        animate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if steps == self.steps {
            return;
        }
        let shown = self.shown(Instant::now());
        self.fade = (animate && !cx.reduce_motion()).then(|| Fade {
            from: resample(&shown, steps.len()),
            start: Instant::now(),
        });
        if steps.len() != self.steps.len() {
            self.editing = None;
            self.active = self.active.filter(|index| *index < steps.len());
        }
        self.steps = steps;
        if let Some(index) = self.editing {
            let color = self.steps[index].color;
            self.editor
                .update(cx, |editor, cx| editor.show(color, window, cx));
        }
        cx.notify();
    }

    pub fn set_kept(&mut self, kept: Vec<Rgb>, cx: &mut Context<Self>) {
        self.kept = kept;
        cx.notify();
    }

    pub fn set_format(&mut self, format: Format, cx: &mut Context<Self>) {
        self.format = format;
        cx.notify();
    }

    pub fn select(&mut self, index: Option<usize>, cx: &mut Context<Self>) {
        self.active = index;
        cx.notify();
    }

    /// Déplace la sélection, en entrant par le bout d'où l'on vient.
    pub fn step_selection(&mut self, forward: bool, cx: &mut Context<Self>) {
        let last = self.steps.len() - 1;
        self.active = Some(match (self.active, forward) {
            (None, true) => 0,
            (None, false) => last,
            (Some(index), true) => (index + 1).min(last),
            (Some(index), false) => index.saturating_sub(1),
        });
        cx.notify();
    }

    fn edit(&mut self, index: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        self.editing = index;
        if let Some(index) = index {
            self.active = Some(index);
            let color = self.steps[index].color;
            self.editor
                .update(cx, |editor, cx| editor.show(color, window, cx));
        }
        cx.notify();
    }

    /// Couleurs à l'écran à l'instant `now`.
    fn shown(&self, now: Instant) -> Vec<Rgb> {
        let targets = self.steps.iter().map(|step| step.color);
        let Some(fade) = &self.fade else {
            return targets.collect();
        };
        let t = now.duration_since(fade.start).as_secs_f64() / FADE.as_secs_f64();
        let eased = 1. - (1. - t.min(1.)).powi(3);
        targets
            .zip(&fade.from)
            .map(|(to, from)| blend(*from, to, eased))
            .collect()
    }

    fn band(
        &self,
        index: usize,
        fill: Rgb,
        sizes: &Sizes,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let texts = texts(cx);
        let Step { color, kind } = self.steps[index];
        let text = ink(color);
        let ink_color = Hsla::from(paint(text));
        let active = self.active == Some(index);
        let code = self.format.write(color);
        let ratio = contrast(color, text);
        let on_white = texts.ratio(contrast(color, Rgb::WHITE));
        let on_black = texts.ratio(contrast(color, Rgb::BLACK));

        h_flex()
            .id(("band", index))
            .test_support()
            .group("band")
            .role(Role::ListBoxOption)
            .aria_label(code.clone())
            .aria_selected(active)
            .relative()
            .flex_1()
            .min_h_0()
            .px_5()
            .gap_4()
            .bg(paint(fill))
            .text_color(ink_color)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.active = Some(index);
                cx.notify();
                cx.emit(RampEvent::Copy(index));
            }))
            .child(
                div()
                    .w(px(20.))
                    .flex_none()
                    .text_size(sizes.small)
                    .font_features(FontFeatures(vec![("tnum".into(), 1)].into()))
                    .child((index + 1).to_string()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .display()
                    .text_size(sizes.code)
                    .line_height(sizes.code * 1.1)
                    .whitespace_nowrap()
                    .child(code),
            )
            .child(self.tools(index, kind, active, [ink_color, paint(color).into()], cx))
            .when(sizes.contrast, |this| {
                this.child(
                    h_flex()
                        .id(("contrast", index))
                        .flex_none()
                        .w(px(88.))
                        .justify_end()
                        .gap_1p5()
                        .whitespace_nowrap()
                        .text_size(sizes.small)
                        .child(texts.ratio(ratio))
                        .child(
                            div()
                                .w(px(32.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(if ratio >= 7. { "AAA" } else { "AA" }),
                        )
                        .tooltip(move |window, cx| {
                            Tooltip::new((texts.contrasts)(&on_white, &on_black)).build(window, cx)
                        }),
                )
            })
            .when(active, |this| {
                this.child(
                    div()
                        .absolute()
                        .inset(px(3.))
                        .rounded(px(6.))
                        .border_2()
                        .border_color(ink_color),
                )
            })
    }

    /// Ajouter à la palette, modifier et verrouiller : visibles au survol, sur la
    /// bande active, et en permanence pour ce qui est fait.
    fn tools(
        &self,
        index: usize,
        kind: StepKind,
        active: bool,
        [ink, fill]: [Hsla; 2],
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let texts = texts(cx);
        let editing = self.editing == Some(index);
        let locked = kind == StepKind::Locked;
        let kept = self.kept.contains(&self.steps[index].color);
        let style = ButtonCustomVariant::new(cx)
            .color(ink.opacity(0.))
            .foreground(ink)
            .hover_foreground(ink)
            .hover(ink.opacity(0.14))
            .active(ink.opacity(0.24));
        // Un cadenas fermé est plein, pour se repérer sans survoler.
        let closed = ButtonCustomVariant::new(cx)
            .color(ink)
            .foreground(fill)
            .hover_foreground(fill)
            .hover(ink.opacity(0.8))
            .active(ink.opacity(0.7));
        let tool = |id: &'static str, icon: IconName, tooltip: &'static str| {
            Button::new((id, index))
                .custom(style)
                .xsmall()
                .icon(Icon::new(icon))
                .tooltip(tooltip)
        };
        let reveal = |shown: bool| {
            div().when(!shown, |this| {
                this.invisible()
                    .group_hover("band", |style| style.visible())
            })
        };
        let (this, editor) = (cx.entity(), self.editor.clone());
        h_flex()
            .flex_none()
            .gap_1()
            .child(
                reveal(active || editing || kept).child(
                    if kept {
                        tool("keep", IconName::Check, texts.remove_from_palette)
                    } else {
                        tool("keep", IconName::Plus, texts.add_to_palette)
                    }
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.stop_propagation();
                        cx.emit(RampEvent::Keep(index));
                    })),
                ),
            )
            .child(
                reveal(active || editing).child(
                    Popover::new(("edit-popover", index))
                        .anchor(Anchor::TopRight)
                        .open(editing)
                        .on_open_change(move |open, window, cx| {
                            let index = open.then_some(index);
                            this.update(cx, |this, cx| this.edit(index, window, cx));
                        })
                        .trigger(tool("edit", IconName::Pencil, texts.edit_step))
                        .content(move |_, _, _| editor.clone()),
                ),
            )
            .child(if kind == StepKind::End {
                // Les extrémités sont déjà fixes : on garde l'alignement.
                div().w(px(20.))
            } else {
                reveal(active || editing || locked).child(
                    if locked {
                        tool("lock", IconName::Lock, texts.unlock)
                            .custom(closed)
                            .bg(ink)
                    } else {
                        tool("lock", IconName::LockOpen, texts.lock)
                    }
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.stop_propagation();
                        cx.emit(RampEvent::ToggleLock(index));
                    })),
                )
            })
    }
}

impl Render for Ramp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        if let Some(fade) = &self.fade {
            if now.duration_since(fade.start) < FADE {
                window.request_animation_frame();
            } else {
                self.fade = None;
            }
        }
        let shown = self.shown(now);
        // Bord réservé à l'ombre quand l'application dessine son propre cadre.
        let margin = 2. * f32::from(window.client_inset().unwrap_or_default());
        let view = window.viewport_size();
        let longest = self
            .steps
            .iter()
            .map(|step| self.format.write(step.color).len())
            .max()
            .unwrap_or_default();
        let sizes = Sizes::new(
            f32::from(view.width) - margin - self.inset[0],
            (f32::from(view.height - TITLE_BAR_HEIGHT) - margin - self.inset[1])
                / self.steps.len() as f32,
            longest,
        );
        v_flex()
            .id("ramp")
            .track_focus(&self.focus)
            .role(Role::ListBox)
            .aria_label(texts(cx).ramp)
            .size_full()
            .children((0..shown.len()).map(|index| self.band(index, shown[index], &sizes, cx)))
    }
}

/// Tailles de texte adaptées à la place disponible.
struct Sizes {
    code: gpui_kit::Pixels,
    small: gpui_kit::Pixels,
    contrast: bool,
}

impl Sizes {
    fn new(width: f32, band: f32, longest: usize) -> Self {
        // Marges, numéro, outils, contraste et espaces entre eux.
        let by_width = |taken: f32| (width - taken) / (longest as f32 * 0.68);
        // Un code long passe avant le contraste.
        let contrast = width >= 420. && by_width(280.) >= 12.;
        let by_width = by_width(if contrast { 280. } else { 180. });
        Self {
            code: px(by_width.min(band * 0.5).clamp(12., 60.)),
            small: px((band * 0.4).clamp(11., 13.)),
            contrast,
        }
    }
}

fn blend(from: Rgb, to: Rgb, t: f64) -> Rgb {
    let channel =
        |from: u8, to: u8| (f64::from(from) + (f64::from(to) - f64::from(from)) * t).round() as u8;
    Rgb::new(
        channel(from.r, to.r),
        channel(from.g, to.g),
        channel(from.b, to.b),
    )
}

/// Étire ou resserre une suite de couleurs sur `count` places.
fn resample(colors: &[Rgb], count: usize) -> Vec<Rgb> {
    let last = colors.len() - 1;
    (0..count)
        .map(|i| {
            let at = (i * last) as f64 / (count - 1) as f64;
            let index = (at as usize).min(last - 1);
            blend(colors[index], colors[index + 1], at - index as f64)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resampling_keeps_the_ends_and_the_order() {
        let colors = [Rgb::BLACK, Rgb::new(100, 0, 0), Rgb::new(200, 0, 0)];
        assert_eq!(resample(&colors, 3), colors);
        let more: Vec<u8> = resample(&colors, 5).iter().map(|c| c.r).collect();
        assert_eq!(more, [0, 50, 100, 150, 200]);
    }

    #[test]
    fn codes_fit_beside_the_panel_in_the_smallest_window() {
        let width = 760. - 304.;
        let sizes = Sizes::new(width, 414. / 17., "oklch(83.07% 0.2571 145.54)".len());
        assert!(sizes.code >= px(12.) && sizes.code <= px(14.) && !sizes.contrast);
        assert!(Sizes::new(width, 414. / 17., "#0EBEFF".len()).contrast);
    }
}

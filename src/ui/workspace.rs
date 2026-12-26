//! État de l'application et raccourcis clavier.

use super::{
    About, CONTEXT, Copy, Deselect, Help, Redo, Swap, ToggleLock, Undo, about_dialog,
    color_field::{ColorField, FieldEvent, Layout},
    controls::PANEL_WIDTH,
    export_dialog::{ExportView, Saved},
    help_dialog,
    ramp::{Ramp, RampEvent},
    texts,
    toast::Toast,
    update_button::Offer,
};
use crate::{
    color::{Format, Rgb},
    history::History,
    palette::{MAX_STEPS, MIN_STEPS, Palette},
    session::Session,
};
use gpui_kit::{
    AppContext, ClipboardItem, Context, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Render, SharedString, Styled, Subscription, Task,
    Window,
    component::{
        ActiveTheme, WindowExt, h_flex,
        slider::{SliderEvent, SliderState},
        v_flex,
    },
    div,
    prelude::*,
};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

/// Réglage continu : ses changements rapprochés s'annulent d'un coup.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Dial {
    From,
    To,
    Steps,
    Step(usize),
}

pub struct Workspace {
    pub(super) palette: Palette,
    pub(super) format: Format,
    pub(super) panel_open: bool,
    pub(super) history: History<Palette, Dial>,
    pub(super) from: Entity<ColorField>,
    pub(super) to: Entity<ColorField>,
    pub(super) steps: Entity<SliderState>,
    ramp: Entity<Ramp>,
    toast: Option<Toast>,
    hide_toast: Option<Task<()>>,
    pub(super) offer: Option<Offer>,
    session_path: Option<PathBuf>,
    pending_save: Option<Task<()>>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    /// Ouvre la session enregistrée à `session_path`, ou les réglages par
    /// défaut. Sans chemin, rien n'est lu ni écrit.
    pub fn new(session_path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Session {
            palette,
            format,
            panel_open,
        } = session_path
            .as_deref()
            .map(Session::load)
            .unwrap_or_default();

        let texts = texts(cx);
        let from = cx.new(|cx| {
            let layout = Layout::Row(texts.from);
            ColorField::new("from", texts.first_color, layout, palette.from, window, cx)
        });
        let to = cx.new(|cx| {
            let layout = Layout::Row(texts.to);
            ColorField::new("to", texts.second_color, layout, palette.to, window, cx)
        });
        let steps = cx.new(|_| {
            SliderState::new()
                .min(MIN_STEPS as f32)
                .max(MAX_STEPS as f32)
                .step(1.)
                .default_value(palette.steps() as f32)
        });
        let ramp = cx.new(|cx| Ramp::new(palette.ramp(), format, window, cx));
        window.focus(&ramp.focus_handle(cx), cx);

        let subscriptions = vec![
            cx.subscribe_in(&from, window, |this, _, event, window, cx| {
                this.on_field(Dial::From, event, window, cx);
            }),
            cx.subscribe_in(&to, window, |this, _, event, window, cx| {
                this.on_field(Dial::To, event, window, cx);
            }),
            cx.subscribe_in(&steps, window, |this, _, event, window, cx| {
                if let SliderEvent::Change(value) = event {
                    let steps = value.end().round() as usize;
                    this.edit(Some(Dial::Steps), window, cx, |palette| {
                        palette.set_steps(steps);
                    });
                }
            }),
            cx.subscribe_in(&ramp, window, Self::on_ramp),
            cx.on_focus_lost(window, |this, window, cx| {
                window.focus(&this.ramp.focus_handle(cx), cx);
            }),
            cx.on_app_quit(|this, _| {
                this.save();
                async {}
            }),
            cx.on_release(|this, _| this.save()),
        ];

        Self {
            palette,
            format,
            panel_open,
            history: History::default(),
            from,
            to,
            steps,
            ramp,
            toast: None,
            hide_toast: None,
            offer: None,
            session_path,
            pending_save: None,
            focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    /// Modifie le dégradé en gardant de quoi revenir en arrière.
    pub(super) fn edit(
        &mut self,
        dial: Option<Dial>,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Palette),
    ) {
        let before = self.palette.clone();
        change(&mut self.palette);
        if self.palette != before {
            self.history.record(before, dial, Instant::now());
            self.refresh(dial.is_none(), window, cx);
        }
    }

    /// Répercute le dégradé sur toutes les vues.
    fn refresh(&mut self, animate: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Palette { from, to, .. } = self.palette;
        self.from
            .update(cx, |field, cx| field.show(from, window, cx));
        self.to.update(cx, |field, cx| field.show(to, window, cx));
        let steps = self.palette.steps() as f32;
        if self.steps.read(cx).value().end() != steps {
            self.steps
                .update(cx, |slider, cx| slider.set_value(steps, window, cx));
        }
        let ramp = self.palette.ramp();
        self.ramp
            .update(cx, |view, cx| view.show(ramp, animate, window, cx));
        self.save_soon(cx);
        cx.notify();
    }

    fn on_field(
        &mut self,
        dial: Dial,
        event: &FieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            FieldEvent::Change { color, live } => {
                let color = *color;
                self.edit(live.then_some(dial), window, cx, |palette| match dial {
                    Dial::To => palette.to = color,
                    _ => palette.from = color,
                });
            }
            FieldEvent::Failed(text) => self.say(text.clone(), None, cx),
        }
    }

    fn on_ramp(
        &mut self,
        _: &Entity<Ramp>,
        event: &RampEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            RampEvent::Copy(index) => self.copy_step(*index, cx),
            RampEvent::ToggleLock(index) => {
                self.edit(None, window, cx, |palette| palette.toggle_lock(*index));
            }
            RampEvent::Edit { index, color, live } => {
                let dial = live.then_some(Dial::Step(*index));
                self.edit(dial, window, cx, |palette| {
                    palette.set_step_color(*index, *color);
                });
            }
            RampEvent::Failed(text) => self.say(text.clone(), None, cx),
        }
    }

    fn copy_step(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(color) = self.palette.colors().get(index).copied() else {
            return;
        };
        let code = self.format.write(color);
        cx.write_to_clipboard(ClipboardItem::new_string(code.clone()));
        self.say((texts(cx).code_copied)(&code).into(), Some(color), cx);
    }

    pub(super) fn say(&mut self, text: SharedString, swatch: Option<Rgb>, cx: &mut Context<Self>) {
        let toast = Toast { text, swatch };
        let duration = toast.duration();
        self.toast = Some(toast);
        // Remplacer la tâche annule la disparition du message précédent.
        self.hide_toast = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(duration).await;
            _ = this.update(cx, |this, cx| {
                this.toast = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(super) fn set_format(&mut self, format: Format, _: &mut Window, cx: &mut Context<Self>) {
        self.format = format;
        self.ramp.update(cx, |ramp, cx| ramp.set_format(format, cx));
        self.save_soon(cx);
        cx.notify();
    }

    pub(super) fn toggle_panel(&mut self, cx: &mut Context<Self>) {
        self.panel_open = !self.panel_open;
        self.save_soon(cx);
        cx.notify();
    }

    pub(super) fn undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(palette) = self.history.undo(self.palette.clone()) {
            self.palette = palette;
            self.refresh(true, window, cx);
        }
    }

    pub(super) fn redo(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(palette) = self.history.redo(self.palette.clone()) {
            self.palette = palette;
            self.refresh(true, window, cx);
        }
    }

    pub(super) fn swap(&mut self, _: &Swap, window: &mut Window, cx: &mut Context<Self>) {
        self.edit(None, window, cx, Palette::swap);
    }

    pub(super) fn help(&mut self, _: &Help, window: &mut Window, cx: &mut Context<Self>) {
        if !window.has_active_dialog(cx) {
            help_dialog::open(window, cx);
        }
    }

    pub(super) fn about(&mut self, _: &About, window: &mut Window, cx: &mut Context<Self>) {
        if !window.has_active_dialog(cx) {
            about_dialog::open(window, cx);
        }
    }

    pub(super) fn export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = ExportView::open(self.palette.clone(), self.format, window, cx);
        cx.subscribe(&view, |this, _, _: &Saved, cx| {
            this.say(texts(cx).image_saved.into(), None, cx);
        })
        .detach();
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.ramp.read(cx).active() {
            self.copy_step(index, cx);
        }
    }

    fn toggle_lock(&mut self, _: &ToggleLock, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.ramp.read(cx).active() {
            self.edit(None, window, cx, |palette| palette.toggle_lock(index));
        }
    }

    fn deselect(&mut self, _: &Deselect, _: &mut Window, cx: &mut Context<Self>) {
        self.ramp.update(cx, |ramp, cx| ramp.select(None, cx));
    }

    /// Touches qui servent aussi aux boutons et au curseur : on ne les traite
    /// que s'ils ne les ont pas prises.
    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let forward = match event.keystroke.key.as_str() {
            "down" | "right" => true,
            "up" | "left" => false,
            "enter" => return self.copy(&Copy, window, cx),
            _ => return,
        };
        self.ramp
            .update(cx, |ramp, cx| ramp.step_selection(forward, cx));
        cx.stop_propagation();
    }

    fn save_soon(&mut self, cx: &mut Context<Self>) {
        self.pending_save = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            _ = this.update(cx, |this, _| this.save());
        }));
    }

    pub(super) fn save(&self) {
        let Some(path) = &self.session_path else {
            return;
        };
        let session = Session {
            palette: self.palette.clone(),
            format: self.format,
            panel_open: self.panel_open,
        };
        if let Err(error) = session.save(path) {
            eprintln!("session non enregistrée ({}) : {error}", path.display());
        }
    }
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let inset = if self.panel_open { PANEL_WIDTH } else { 0. };
        self.ramp.update(cx, |ramp, cx| {
            if ramp.inset != inset {
                ramp.inset = inset;
                cx.notify();
            }
        });
        v_flex()
            .size_full()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(Self::redo))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::toggle_lock))
            .on_action(cx.listener(Self::swap))
            .on_action(cx.listener(Self::help))
            .on_action(cx.listener(Self::about))
            .on_action(cx.listener(Self::deselect))
            .on_key_down(cx.listener(Self::on_key))
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(self.title_bar(cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .when(self.panel_open, |this| this.child(self.controls(cx)))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .child(self.ramp.clone())
                            .children(self.toast.clone()),
                    ),
            )
    }
}

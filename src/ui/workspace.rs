//! État de l'application et raccourcis clavier.

use super::{
    About, CONTEXT, Copy, Deselect, Help, Keep, MyColors, Redo, Save, Swap, ToggleLock, Undo,
    about_dialog,
    color_field::{ColorField, FieldEvent, Layout},
    controls::PANEL_WIDTH,
    export_dialog::{ExportEvent, ExportView},
    help_dialog,
    library_dialog::{LibraryDialog, Shelf, ShelfEvent, Shown, Tab},
    palette_bar::{BAR_HEIGHT, Editing},
    ramp::{Ramp, RampEvent},
    texts,
    toast::Toast,
    update_button::Offer,
};
use crate::{
    changelog,
    color::{Format, Rgb},
    export::Sheet,
    history::History,
    library::{Content, Id, Library},
    palette::{MAX_STEPS, MIN_STEPS, Palette},
    session::Session,
    swatches::Swatches,
};
use gpui_kit::{
    App, AppContext, ClipboardItem, Context, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Render, ScrollHandle, SharedString, Styled,
    Subscription, Task, Window,
    component::{
        ActiveTheme, WindowExt, h_flex,
        slider::{SliderEvent, SliderState},
        v_flex,
    },
    div,
    prelude::*,
};
use semver::Version;
use std::{
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// Réglage continu : ses changements rapprochés s'annulent d'un coup.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Dial {
    From,
    To,
    Steps,
    Step(usize),
    /// Nom d'une couleur de la palette.
    Name(Rgb),
}

/// Ce que l'on retrouve en annulant.
#[derive(Clone, PartialEq)]
pub(super) struct State {
    palette: Palette,
    gradient: Option<Id>,
    swatches: Swatches,
    swatches_id: Option<Id>,
}

pub struct Workspace {
    pub(super) palette: Palette,
    /// Le dégradé ouvert parmi ceux enregistrés.
    pub(super) gradient: Option<Id>,
    gradients: Entity<Library<Palette>>,
    /// Les couleurs réunies de plusieurs dégradés.
    pub(super) swatches: Swatches,
    /// La palette ouverte parmi celles enregistrées.
    pub(super) swatches_id: Option<Id>,
    palettes: Entity<Library<Swatches>>,
    pub(super) swatches_scroll: ScrollHandle,
    pub(super) editing: Option<Editing>,
    pub(super) format: Format,
    pub(super) panel_open: bool,
    pub(super) history: History<State, Dial>,
    pub(super) from: Entity<ColorField>,
    pub(super) to: Entity<ColorField>,
    pub(super) steps: Entity<SliderState>,
    ramp: Entity<Ramp>,
    toast: Option<Toast>,
    hide_toast: Option<Task<()>>,
    pub(super) offer: Option<Offer>,
    session_path: Option<PathBuf>,
    /// L'application a déjà servi ici.
    pub(super) returning: bool,
    /// La version qui a écrit la session retrouvée à l'ouverture.
    pub(super) last_version: Option<Version>,
    pub(super) news_read: Option<Version>,
    pending_save: Option<Task<()>>,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    /// Ouvre la session enregistrée à `session_path`, ou les réglages par
    /// défaut, et les couleurs rangées à côté. Sans chemin, rien n'est lu ni
    /// écrit.
    pub fn new(session_path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Session {
            palette,
            gradient,
            swatches,
            swatches_id,
            format,
            panel_open,
            version,
            news_read,
        } = session_path
            .as_deref()
            .map(Session::load)
            .unwrap_or_default();
        let returning = session_path.as_deref().is_some_and(Path::exists);
        let folder = session_path.as_deref().and_then(|path| path.parent());
        let gradients = cx.new(|_| Library::load(folder));
        let palettes = cx.new(|_| Library::load(folder));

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
        ramp.update(cx, |ramp, cx| ramp.set_kept(swatches.colors(), cx));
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
            cx.observe(&gradients, |_, _, cx| cx.notify()),
            cx.observe(&palettes, |_, _, cx| cx.notify()),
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
            gradient,
            gradients,
            swatches,
            swatches_id,
            palettes,
            swatches_scroll: ScrollHandle::new(),
            editing: None,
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
            returning,
            last_version: version,
            news_read,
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
        self.change(dial, window, cx, |this| change(&mut this.palette));
    }

    /// Modifie le dégradé ou la palette en gardant de quoi revenir en arrière.
    pub(super) fn change(
        &mut self,
        dial: Option<Dial>,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Self),
    ) {
        let before = self.state();
        change(self);
        if self.state() != before {
            self.history.record(before, dial, Instant::now());
            self.refresh(dial.is_none(), window, cx);
        }
    }

    fn state(&self) -> State {
        State {
            palette: self.palette.clone(),
            gradient: self.gradient,
            swatches: self.swatches.clone(),
            swatches_id: self.swatches_id,
        }
    }

    fn restore(&mut self, state: State, window: &mut Window, cx: &mut Context<Self>) {
        State {
            palette: self.palette,
            gradient: self.gradient,
            swatches: self.swatches,
            swatches_id: self.swatches_id,
        } = state;
        self.editing = None;
        self.refresh(true, window, cx);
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
        let kept = self.swatches.colors();
        self.ramp.update(cx, |view, cx| {
            view.set_kept(kept, cx);
            view.show(ramp, animate, window, cx);
        });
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
            RampEvent::Keep(index) => self.keep_step(*index, window, cx),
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
        let toast = Toast {
            text,
            swatch,
            number: self.toast.as_ref().map_or(0, |toast| toast.number + 1),
        };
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
        if let Some(state) = self.history.undo(self.state()) {
            self.restore(state, window, cx);
        }
    }

    pub(super) fn redo(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(state) = self.history.redo(self.state()) {
            self.restore(state, window, cx);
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

    /// Enregistre le dégradé ouvert, ou demande un nom s'il n'en a pas.
    pub(super) fn save_gradient(&mut self, _: &Save, window: &mut Window, cx: &mut Context<Self>) {
        if !window.has_active_dialog(cx) {
            let saved = update(&self.gradients, self.gradient, &self.palette, cx);
            self.after_saving(Tab::Gradients, saved, window, cx);
        }
    }

    pub(super) fn save_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let saved = update(&self.palettes, self.swatches_id, &self.swatches, cx);
        self.after_saving(Tab::Palettes, saved, window, cx);
    }

    fn after_saving(
        &mut self,
        tab: Tab,
        saved: io::Result<Option<Id>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match saved {
            Ok(Some(id)) => self.on_saved(tab, id, cx),
            Ok(None) => self.open_library(tab, true, window, cx),
            Err(error) => {
                let text = (texts(cx).not_saved)(&error.to_string());
                self.say(text.into(), None, cx);
            }
        }
    }

    fn on_saved(&mut self, tab: Tab, id: Id, cx: &mut Context<Self>) {
        // Annuler ramène d'anciennes couleurs, mais de ce qui vient d'être
        // nommé : l'enregistrer de nouveau ne doit pas écraser autre chose.
        let slot = |state: &State| match tab {
            Tab::Gradients => state.gradient,
            Tab::Palettes => state.swatches_id,
        };
        let before = match tab {
            Tab::Gradients => self.gradient.replace(id),
            Tab::Palettes => self.swatches_id.replace(id),
        };
        self.history.change_neighbors(
            |state| slot(state) == before,
            |state| match tab {
                Tab::Gradients => state.gradient = Some(id),
                Tab::Palettes => state.swatches_id = Some(id),
            },
        );
        self.save_soon(cx);
        if let Some(name) = self.entry_name(tab, cx) {
            self.say((texts(cx).saved)(&name).into(), None, cx);
        }
    }

    /// Le nom du dégradé ou de la palette à l'écran, s'il est enregistré.
    fn entry_name(&self, tab: Tab, cx: &App) -> Option<String> {
        Some(match tab {
            Tab::Gradients => self.gradients.read(cx).get(self.gradient?)?.name.clone(),
            Tab::Palettes => self.palettes.read(cx).get(self.swatches_id?)?.name.clone(),
        })
    }

    /// Ce nom, et s'il a changé depuis.
    pub(super) fn entry_label(&self, tab: Tab, cx: &App) -> Option<SharedString> {
        let name = self.entry_name(tab, cx)?;
        let same = match tab {
            Tab::Gradients => self.gradients.read(cx).get(self.gradient?)?.content == self.palette,
            Tab::Palettes => {
                self.palettes.read(cx).get(self.swatches_id?)?.content == self.swatches
            }
        };
        Some(if same {
            name.into()
        } else {
            (texts(cx).modified)(&name).into()
        })
    }

    pub(super) fn my_colors(&mut self, _: &MyColors, window: &mut Window, cx: &mut Context<Self>) {
        if !window.has_active_dialog(cx) {
            self.open_library(Tab::Gradients, false, window, cx);
        }
    }

    fn open_library(
        &mut self,
        tab: Tab,
        naming: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let State {
            palette,
            gradient,
            swatches,
            swatches_id,
        } = self.state();
        let gradients = self.shelf(
            Tab::Gradients,
            self.gradients.clone(),
            palette,
            gradient,
            |this, content, id| (this.palette, this.gradient) = (content, Some(id)),
            window,
            cx,
        );
        let palettes = self.shelf(
            Tab::Palettes,
            self.palettes.clone(),
            swatches,
            swatches_id,
            |this, content, id| (this.swatches, this.swatches_id) = (content, Some(id)),
            window,
            cx,
        );
        LibraryDialog::open(tab, naming, gradients, palettes, window, cx);
    }

    /// Un onglet de « Mes couleurs ». `open` met à l'écran l'entrée choisie.
    #[allow(clippy::too_many_arguments)]
    fn shelf<T: Shown>(
        &mut self,
        tab: Tab,
        library: Entity<Library<T>>,
        content: T,
        current: Option<Id>,
        open: impl Fn(&mut Self, T, Id) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<Shelf<T>> {
        let shelf = cx.new(|cx| Shelf::new(library.clone(), content, current, window, cx));
        cx.subscribe_in(
            &shelf,
            window,
            move |this, _, event, window, cx| match *event {
                ShelfEvent::Saved(id) => this.on_saved(tab, id, cx),
                ShelfEvent::Open(id) => {
                    let entry = library.read(cx).get(id);
                    if let Some(content) = entry.map(|entry| entry.content.clone()) {
                        this.change(None, window, cx, |this| open(this, content, id));
                    }
                }
            },
        )
        .detach();
        shelf
    }

    pub(super) fn export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.entry_name(Tab::Gradients, cx).unwrap_or_default();
        self.open_export(Sheet::of_gradient(&self.palette, &name), window, cx);
    }

    pub(super) fn export_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.entry_name(Tab::Palettes, cx).unwrap_or_default();
        let swatches = self.swatches.all().iter();
        let swatches = swatches.map(|swatch| (swatch.name.as_str(), swatch.color));
        self.open_export(Sheet::of_swatches(swatches, &name), window, cx);
    }

    fn open_export(&mut self, sheet: Sheet, window: &mut Window, cx: &mut Context<Self>) {
        let view = ExportView::open(sheet, self.format, window, cx);
        cx.subscribe(&view, |this, _, event, cx| {
            let text = match event {
                ExportEvent::Copied => texts(cx).export_copied.into(),
                ExportEvent::Saved => texts(cx).file_saved.into(),
                ExportEvent::Opened(app) => (texts(cx).opened)(*app).into(),
            };
            this.say(text, None, cx);
        })
        .detach();
    }

    fn keep_step(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(color) = self.palette.colors().get(index).copied() {
            self.editing = None;
            self.change(None, window, cx, |this| this.swatches.toggle(color));
            let last = self.swatches.all().len().saturating_sub(1);
            self.swatches_scroll.scroll_to_item(last);
        }
    }

    fn keep(&mut self, _: &Keep, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.ramp.read(cx).active() {
            self.keep_step(index, window, cx);
        }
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
            gradient: self.gradient,
            swatches: self.swatches.clone(),
            swatches_id: self.swatches_id,
            format: self.format,
            panel_open: self.panel_open,
            version: Some(changelog::current()),
            news_read: self.news_read.clone(),
        };
        if let Err(error) = session.save(path) {
            eprintln!("session non enregistrée ({}) : {error}", path.display());
        }
    }
}

/// Met à jour l'entrée ouverte. Rien s'il n'y en a pas, ou plus.
fn update<T: Content + 'static>(
    library: &Entity<Library<T>>,
    id: Option<Id>,
    content: &T,
    cx: &mut App,
) -> io::Result<Option<Id>> {
    let Some(id) = id else {
        return Ok(None);
    };
    let found = library.update(cx, |library, cx| {
        cx.notify();
        library.update(id, content)
    })?;
    Ok(found.then_some(id))
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let inset = [
            if self.panel_open { PANEL_WIDTH } else { 0. },
            if self.has_palette(cx) { BAR_HEIGHT } else { 0. },
        ];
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
            .on_action(cx.listener(Self::save_gradient))
            .on_action(cx.listener(Self::my_colors))
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(Self::redo))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::keep))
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
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_h_0()
                                    .child(self.ramp.clone())
                                    .children(self.toast.clone()),
                            )
                            .when(self.has_palette(cx), |this| {
                                this.child(self.palette_bar(cx))
                            }),
                    ),
            )
    }
}

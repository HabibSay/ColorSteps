//! « Mes couleurs » : les dégradés et les palettes, à enregistrer sous un nom, à
//! retrouver et à ranger.

use super::{
    Undo,
    controls::segmented,
    texts,
    texts::Texts,
    theme::{DANGER_TEXT, paint},
};
use crate::{
    color::Rgb,
    library::{Change, Content, Id, Library},
    palette::Palette,
    swatches::Swatches,
};
use gpui_kit::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, Styled, Subscription, TestSupportExt, Window,
    assets::IconName,
    component::{
        ActiveTheme, Disableable, Selectable, Sizable, WindowExt,
        button::{Button, ButtonVariants},
        h_flex,
        input::{self, Input, InputEvent, InputState},
        v_flex,
    },
    div,
    prelude::*,
    px, rgb,
};
use std::{cell::Cell, io};

/// Contexte clavier de la fenêtre.
const CONTEXT: &str = "ColorStepsLibrary";
/// Pendant la saisie d'un nom, annuler ne concerne que ce nom.
pub const OUTSIDE_INPUT: &str = "ColorStepsLibrary && !Input";

/// Hauteur d'une ligne de la liste.
const ROW: f32 = 44.;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Gradients,
    Palettes,
}

pub enum ShelfEvent {
    Open(Id),
    Saved(Id),
}

/// Ce que la fenêtre sait montrer.
pub trait Shown: Content + 'static {
    fn colors(&self) -> Vec<Rgb>;
    /// Ce qui s'affiche dans le nom encore vide.
    fn name_example(texts: &Texts) -> &'static str;
    /// Ce qu'il faut faire quand rien n'est enregistré.
    fn hint(&self, texts: &Texts) -> &'static str;
}

impl Shown for Palette {
    fn colors(&self) -> Vec<Rgb> {
        self.colors()
    }

    fn name_example(texts: &Texts) -> &'static str {
        texts.gradient_name_example
    }

    fn hint(&self, texts: &Texts) -> &'static str {
        texts.no_gradients
    }
}

impl Shown for Swatches {
    fn colors(&self) -> Vec<Rgb> {
        self.colors()
    }

    fn name_example(texts: &Texts) -> &'static str {
        texts.palette_name_example
    }

    fn hint(&self, texts: &Texts) -> &'static str {
        if self.is_empty() {
            texts.no_colors
        } else {
            texts.no_palettes
        }
    }
}

/// La fenêtre et ses deux onglets.
pub struct LibraryDialog {
    tab: Tab,
    pub gradients: Entity<Shelf<Palette>>,
    pub palettes: Entity<Shelf<Swatches>>,
}

impl LibraryDialog {
    /// `naming` place le curseur dans le nom, pour enregistrer aussitôt.
    pub fn open(
        tab: Tab,
        naming: bool,
        gradients: Entity<Shelf<Palette>>,
        palettes: Entity<Shelf<Swatches>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let view = cx.new(|_| Self {
            tab,
            gradients,
            palettes,
        });
        let opening = Cell::new(true);
        window.open_dialog(cx, move |dialog, window, cx| {
            if opening.replace(false) {
                view.update(cx, |this, cx| this.focus(naming, window, cx));
            }
            dialog
                .title(texts(cx).my_colors)
                .w(px(520.))
                // Entrée valide un nom ; elle ne ferme pas la fenêtre.
                .on_ok(|_, _, _| false)
                .child(view.clone())
        });
    }

    fn focus(&self, naming: bool, window: &mut Window, cx: &mut Context<Self>) {
        match self.tab {
            Tab::Gradients => self.gradients.update(cx, |shelf, cx| {
                shelf.focus(naming, window, cx);
            }),
            Tab::Palettes => self.palettes.update(cx, |shelf, cx| {
                shelf.focus(naming, window, cx);
            }),
        }
    }
}

impl Render for LibraryDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let texts = texts(cx);
        v_flex()
            .gap_4()
            .pt_2()
            .child(segmented(
                "library-tab",
                [
                    (Tab::Gradients, texts.gradients),
                    (Tab::Palettes, texts.palettes),
                ],
                self.tab,
                cx,
                cx.listener(|this, tab: &Tab, window, cx| {
                    this.tab = *tab;
                    this.focus(false, window, cx);
                    cx.notify();
                }),
            ))
            .child(match self.tab {
                Tab::Gradients => self.gradients.clone().into_any_element(),
                Tab::Palettes => self.palettes.clone().into_any_element(),
            })
    }
}

/// Un onglet : ce qui est à l'écran, puis ce qui est enregistré.
pub struct Shelf<T: Shown> {
    library: Entity<Library<T>>,
    /// Ce qui est à l'écran, que l'on peut enregistrer.
    content: T,
    /// L'entrée de la liste dont il vient.
    current: Option<Id>,
    name: Entity<InputState>,
    renaming: Option<Renaming>,
    error: Option<SharedString>,
    focus: FocusHandle,
    _name_events: Subscription,
}

struct Renaming {
    id: Id,
    input: Entity<InputState>,
    _events: Subscription,
}

impl<T: Shown> EventEmitter<ShelfEvent> for Shelf<T> {}

impl<T: Shown> Shelf<T> {
    pub fn new(
        library: Entity<Library<T>>,
        content: T,
        current: Option<Id>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        library.update(cx, |library, _| library.reload());
        let known = current.and_then(|id| library.read(cx).get(id));
        let known = known.map(|entry| entry.name.clone());
        let name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(T::name_example(texts(cx)))
                .default_value(known.unwrap_or_default())
        });
        let _name_events =
            cx.subscribe_in(&name, window, |this, _, event, window, cx| match event {
                InputEvent::PressEnter { .. } => this.save(window, cx),
                InputEvent::Change => cx.notify(),
                _ => {}
            });
        Self {
            library,
            content,
            current,
            name,
            renaming: None,
            error: None,
            focus: cx.focus_handle(),
            _name_events,
        }
    }

    fn focus(&self, naming: bool, window: &mut Window, cx: &mut Context<Self>) {
        if naming {
            self.name.update(cx, |name, cx| name.focus(window, cx));
        } else {
            self.focus.focus(window, cx);
        }
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value();
        let current = self.current.filter(|id| {
            let entry = self.library.read(cx).get(*id);
            entry.is_some_and(|entry| entry.name == name.trim())
        });
        let saved = self.library.update(cx, |library, cx| {
            cx.notify();
            match current {
                Some(id) if library.update(id, &self.content)? => Ok(Some(id)),
                _ => library.add(&name, &self.content),
            }
        });
        match saved {
            Ok(Some(id)) => {
                self.close_with(ShelfEvent::Saved(id), window, cx);
            }
            Ok(None) => {}
            Err(error) => self.fail(&error, cx),
        }
    }

    /// Ferme après avoir prévenu : un évènement émis par une vue déjà fermée se
    /// perd.
    fn close_with(&mut self, event: ShelfEvent, window: &mut Window, cx: &mut Context<Self>) {
        cx.emit(event);
        cx.defer_in(window, |_, window, cx| window.close_dialog(cx));
    }

    fn fail(&mut self, error: &io::Error, cx: &mut Context<Self>) {
        self.error = Some((texts(cx).not_saved)(&error.to_string()).into());
        cx.notify();
    }

    /// Range la liste, puis rend le clavier à la fenêtre : la ligne qui l'avait
    /// a pu disparaître.
    fn change(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Library<T>) -> io::Result<()>,
    ) {
        self.focus.focus(window, cx);
        self.apply(cx, change);
    }

    fn apply(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Library<T>) -> io::Result<()>,
    ) {
        self.renaming = None;
        self.error = None;
        let changed = self.library.update(cx, |library, cx| {
            cx.notify();
            change(library)
        });
        if let Err(error) = changed {
            self.fail(&error, cx);
        }
        cx.notify();
    }

    fn start_renaming(&mut self, id: Id, window: &mut Window, cx: &mut Context<Self>) {
        let Some(entry) = self.library.read(cx).get(id) else {
            return;
        };
        let name = entry.name.clone();
        let input = cx.new(|cx| InputState::new(window, cx).default_value(name));
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
        let _events = cx.subscribe_in(&input, window, move |this, input, event, window, cx| {
            let name = input.read(cx).value();
            match event {
                InputEvent::PressEnter { .. } => {
                    this.change(window, cx, |library| library.rename(id, &name));
                }
                // Le clavier est déjà ailleurs, on l'y laisse. Passer à une autre
                // application, en revanche, n'interrompt pas la saisie.
                InputEvent::Blur if !input.focus_handle(cx).is_focused(window) => {
                    this.apply(cx, |library| library.rename(id, &name));
                }
                _ => {}
            }
        });
        self.renaming = Some(Renaming { id, input, _events });
        cx.notify();
    }

    fn stop_renaming(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.renaming.take().is_some() {
            self.focus.focus(window, cx);
            cx.notify();
        } else {
            cx.propagate();
        }
    }

    fn undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        self.change(window, cx, Library::undo);
    }

    fn save_row(&self, cx: &mut Context<Self>) -> impl IntoElement + use<T> {
        let texts = texts(cx);
        h_flex()
            .gap_3()
            .child(strip(&self.content.colors(), cx))
            .child(
                div().flex_1().min_w_0().child(
                    Input::new(&self.name)
                        .id("entry-name")
                        .aria_label(texts.entry_name),
                ),
            )
            .child(
                Button::new("entry-save")
                    .primary()
                    .label(texts.save)
                    .disabled(self.name.read(cx).value().trim().is_empty())
                    .on_click(cx.listener(|this, _, window, cx| this.save(window, cx))),
            )
    }

    fn row(&self, place: usize, cx: &mut Context<Self>) -> impl IntoElement + use<T> {
        let texts = texts(cx);
        let entry = &self.library.read(cx).entries()[place];
        let id = entry.id;
        let name = SharedString::from(&entry.name);
        let strip = strip(&entry.content.colors(), cx);
        let tool = |id: &'static str, icon: IconName, tooltip| {
            Button::new((id, place))
                .ghost()
                .small()
                .icon(icon)
                .tooltip(tooltip)
        };
        let row = h_flex().h(px(ROW)).flex_none().gap_1();
        if let Some(renaming) = self.renaming.as_ref().filter(|renaming| renaming.id == id) {
            return row.gap_3().px_2().child(strip).child(
                div().flex_1().min_w_0().child(
                    Input::new(&renaming.input)
                        .id("new-name")
                        .aria_label(texts.entry_name),
                ),
            );
        }
        row.child(
            Button::new(("entry", place))
                .ghost()
                .flex_1()
                .min_w_0()
                .h_full()
                .px_2()
                .justify_start()
                .selected(self.current == Some(id))
                .accessibility_label(name.clone())
                .child(
                    h_flex()
                        .w_full()
                        .gap_3()
                        .child(strip)
                        .child(div().flex_1().min_w_0().truncate().child(name)),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.close_with(ShelfEvent::Open(id), window, cx);
                })),
        )
        .child(
            tool("rename", IconName::Pencil, texts.rename).on_click(
                cx.listener(move |this, _, window, cx| this.start_renaming(id, window, cx)),
            ),
        )
        .child(
            tool("duplicate", IconName::CopyPlus, texts.duplicate).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.change(window, cx, |library| library.duplicate(id));
                },
            )),
        )
        .child(
            tool("delete", IconName::Trash, texts.delete).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.change(window, cx, |library| library.delete(id));
                },
            )),
        )
    }

    /// Ce qui vient de changer, à annuler d'un clic.
    fn last_change(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<T>> {
        let texts = texts(cx);
        let text = match self.library.read(cx).last_change()? {
            Change::Renamed { name, .. } => (texts.renamed)(name),
            Change::Duplicated { name, .. } => (texts.duplicated)(name),
            Change::Deleted { entry, .. } => (texts.deleted)(&entry.name),
        };
        Some(
            h_flex()
                .gap_2()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(div().min_w_0().truncate().child(text))
                .child(
                    Button::new("undo-change")
                        .small()
                        .label(texts.undo)
                        .on_click(cx.listener(|this, _, window, cx| this.undo(&Undo, window, cx))),
                ),
        )
    }
}

/// Aperçu des couleurs, bord à bord. Le contour montre aussi celles qui se
/// confondent avec la fenêtre.
fn strip(colors: &[Rgb], cx: &App) -> impl IntoElement + use<> {
    h_flex()
        .w(px(132.))
        .h(px(28.))
        .flex_none()
        .border_1()
        .border_color(cx.theme().foreground.opacity(0.25))
        .children(
            colors
                .iter()
                .map(|color| div().flex_1().h_full().bg(paint(*color))),
        )
}

impl<T: Shown> Render for Shelf<T> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.library.read(cx).entries().len();
        let muted = cx.theme().muted_foreground;
        v_flex()
            .id("library")
            .test_support()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(|this, _: &input::Escape, window, cx| {
                this.stop_renaming(window, cx);
            }))
            .gap_4()
            .when(!self.content.colors().is_empty(), |this| {
                this.child(self.save_row(cx))
            })
            .child(if count == 0 {
                div()
                    .text_sm()
                    .text_color(muted)
                    .child(self.content.hint(texts(cx)))
                    .into_any_element()
            } else {
                v_flex()
                    .id("entries")
                    // Les aperçus s'alignent sur le titre, le fond déborde.
                    .mx(px(-8.))
                    // Une ligne coupée montre que la liste continue.
                    .max_h(px(6.5 * ROW))
                    .overflow_y_scroll()
                    .children((0..count).map(|place| self.row(place, cx).into_any_element()))
                    .into_any_element()
            })
            .children(self.last_change(cx))
            .when_some(self.error.clone(), |this, error| {
                this.child(div().text_sm().text_color(rgb(DANGER_TEXT)).child(error))
            })
    }
}

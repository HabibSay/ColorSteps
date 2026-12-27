//! Export du dégradé en code ou en fichier.

use super::{controls::segmented, texts, theme::DANGER_TEXT};
use crate::{
    adobe::{App, Refusal},
    color::Format,
    export::{Export, Sheet},
    files::File,
};
use anyhow::{Context as _, bail};
use gpui_kit::{
    Anchor, AnyElement, AppContext, ClipboardItem, Context, Entity, EventEmitter, Global,
    IntoElement, ParentElement, Render, SharedString, Styled, TestSupportExt, Window,
    assets::IconName,
    component::{
        ActiveTheme, WindowExt,
        button::{Button, ButtonVariants},
        h_flex,
        menu::{DropdownMenu, PopupMenuItem},
        v_flex,
    },
    div,
    prelude::*,
    px, rgb,
};
use std::{path::PathBuf, sync::Arc};

/// Ce qui vient d'aboutir, à annoncer.
pub enum ExportEvent {
    Copied,
    Saved,
    Opened(App),
}

type Open = dyn Fn(App, &Sheet) -> Result<(), Refusal> + Send + Sync;

/// Les logiciels Adobe de cet ordinateur, et comment leur envoyer des couleurs.
/// Les tests en mettent de faux.
#[derive(Clone)]
pub struct DesignApps {
    pub installed: Vec<App>,
    pub open: Arc<Open>,
}

impl Global for DesignApps {}

impl DesignApps {
    pub fn of_this_computer() -> Self {
        let installed = App::ALL.into_iter().filter(|app| app.is_installed());
        Self {
            installed: installed.collect(),
            open: Arc::new(App::open),
        }
    }
}

pub struct ExportView {
    sheet: Sheet,
    format: Format,
    kind: Export,
    /// Le logiciel qui démarre, le temps qu'il réponde.
    opening: Option<App>,
    error: Option<SharedString>,
}

impl EventEmitter<ExportEvent> for ExportView {}

impl ExportView {
    pub fn open(
        sheet: Sheet,
        format: Format,
        window: &mut Window,
        cx: &mut gpui_kit::App,
    ) -> Entity<Self> {
        let title = if sheet.is_gradient() {
            texts(cx).export_title
        } else {
            texts(cx).export_palette
        };
        let view = cx.new(|_| Self {
            kind: Export::kinds(&sheet)[0],
            sheet,
            format,
            opening: None,
            error: None,
        });
        let content = view.clone();
        window.open_dialog(cx, move |dialog, _, _| {
            dialog.title(title).w(px(640.)).child(content.clone())
        });
        view
    }

    fn text(&self) -> String {
        self.kind.write(&self.sheet, self.format)
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.text()));
        cx.emit(ExportEvent::Copied);
    }

    fn open_in(&mut self, app: App, window: &mut Window, cx: &mut Context<Self>) {
        self.error = None;
        self.opening = Some(app);
        let open = cx.global::<DesignApps>().open.clone();
        let sheet = self.sheet.clone();
        cx.spawn_in(window, async move |this, cx| {
            let opened = cx
                .background_executor()
                .spawn(async move { open(app, &sheet) })
                .await;
            _ = this.update_in(cx, |this, window, cx| {
                this.opening = None;
                let texts = texts(cx);
                let error = match opened {
                    Ok(()) => {
                        cx.emit(ExportEvent::Opened(app));
                        window.close_dialog(cx);
                        return;
                    }
                    Err(Refusal::Forbidden) => (texts.opening_forbidden)(app),
                    Err(Refusal::Other(error)) => (texts.not_opened)(app, &format!("{error:#}")),
                };
                this.error = Some(error.into());
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Un bouton pour le seul logiciel installé, un menu s'il y en a deux.
    fn open_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let texts = texts(cx);
        let installed = &cx.global::<DesignApps>().installed;
        let button = Button::new("export-open").icon(IconName::ExternalLink);
        if let Some(app) = self.opening {
            let button = button.label((texts.opening)(app)).loading(true);
            return Some(button.into_any_element());
        }
        Some(match installed[..] {
            [] => return None,
            [app] => button
                .label((texts.open_in_app)(app))
                .on_click(cx.listener(move |this, _, window, cx| this.open_in(app, window, cx)))
                .into_any_element(),
            _ => {
                let view = cx.entity();
                let installed = installed.clone();
                button
                    .label(texts.open_in)
                    .dropdown_caret(true)
                    .dropdown_menu_with_anchor(Anchor::BottomLeft, move |menu, _, _| {
                        installed.iter().fold(menu, |menu, app| {
                            let (view, app) = (view.clone(), *app);
                            menu.item(PopupMenuItem::new(app.name()).on_click(
                                move |_, window, cx| {
                                    view.update(cx, |this, cx| this.open_in(app, window, cx));
                                },
                            ))
                        })
                    })
                    .into_any_element()
            }
        })
    }

    fn save(&mut self, file: File, window: &mut Window, cx: &mut Context<Self>) {
        let texts = texts(cx);
        self.error = None;
        let folder = match file {
            File::Image => dirs::picture_dir(),
            File::Adobe | File::Figma | File::Sketch => dirs::document_dir(),
        };
        let folder = folder
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        let path = cx.prompt_for_new_path(&folder, Some(&file.file_name(&self.sheet)));
        let sheet = self.sheet.clone();
        cx.spawn_in(window, async move |this, cx| {
            let saved = async {
                let path = match path.await {
                    Ok(Ok(path)) => path,
                    Ok(Err(error)) => {
                        eprintln!("fenêtre d'enregistrement : {error:#}");
                        bail!(texts.no_save_dialog);
                    }
                    Err(_) => None,
                };
                let Some(path) = path else {
                    return Ok(false);
                };
                cx.background_executor()
                    .spawn(async move {
                        let path = with_extension(path, file.extension());
                        std::fs::write(&path, file.write(&sheet)?)
                            .with_context(|| format!("{}", path.display()))
                    })
                    .await?;
                Ok(true)
            }
            .await;
            _ = this.update_in(cx, |this, window, cx| match saved {
                Ok(true) => {
                    cx.emit(ExportEvent::Saved);
                    window.close_dialog(cx);
                }
                Ok(false) => {}
                Err(error) => {
                    this.error = Some((texts.file_not_saved)(&format!("{error:#}")).into());
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
}

/// Les fenêtres d'enregistrement laissent taper un nom sans extension.
fn with_extension(path: PathBuf, expected: &str) -> PathBuf {
    match path.extension() {
        Some(extension) if extension.eq_ignore_ascii_case(expected) => path,
        _ => {
            let mut name = path.into_os_string();
            name.push(".");
            name.push(expected);
            name.into()
        }
    }
}

impl Render for ExportView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let texts = texts(cx);
        let open_button = self.open_button(cx);
        let theme = cx.theme();
        let text = SharedString::from(self.text());
        let view = cx.entity();
        v_flex()
            .gap_4()
            .pt_2()
            .child(segmented(
                "export-kind",
                Export::kinds(&self.sheet)
                    .iter()
                    .map(|kind| (*kind, kind.label())),
                self.kind,
                cx,
                cx.listener(|this, kind: &Export, _, cx| {
                    this.kind = *kind;
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .id("export-text")
                    .test_support()
                    .aria_label(text.clone())
                    .h(px(240.))
                    .overflow_y_scroll()
                    .p_3()
                    .rounded(theme.radius)
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.muted)
                    .font_family(theme.mono_font_family.clone())
                    .text_xs()
                    .line_height(px(18.))
                    .child(text),
            )
            .when_some(self.error.clone(), |this, error| {
                this.child(
                    div()
                        .id("export-error")
                        .test_support()
                        .aria_label(error.clone())
                        .text_sm()
                        .text_color(rgb(DANGER_TEXT))
                        .child(error),
                )
            })
            .child(
                h_flex()
                    .gap_2()
                    .justify_end()
                    .children(open_button)
                    .child(
                        Button::new("export-save")
                            .icon(IconName::FileDown)
                            .label(texts.save_as)
                            .dropdown_caret(true)
                            .dropdown_menu_with_anchor(Anchor::BottomLeft, move |menu, _, _| {
                                File::ALL.into_iter().fold(menu, |menu, file| {
                                    let label =
                                        format!("{} (.{})", texts.file(file), file.extension());
                                    let view = view.clone();
                                    menu.item(PopupMenuItem::new(label).on_click(
                                        move |_, window, cx| {
                                            view.update(cx, |this, cx| this.save(file, window, cx));
                                        },
                                    ))
                                })
                            }),
                    )
                    .child(
                        Button::new("export-copy")
                            .primary()
                            .icon(IconName::Copy)
                            .label(texts.copy)
                            .on_click(cx.listener(|this, _, _, cx| this.copy(cx))),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_always_end_in_the_right_extension() {
        for (typed, saved) in [
            ("a", "a.png"),
            ("a.png", "a.png"),
            ("a.PNG", "a.PNG"),
            ("v1.2", "v1.2.png"),
            ("a.ase", "a.ase.png"),
        ] {
            assert_eq!(with_extension(typed.into(), "png"), PathBuf::from(saved));
        }
    }
}

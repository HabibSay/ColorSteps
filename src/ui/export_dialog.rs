//! Export du dégradé en code ou en fichier.

use super::{controls::segmented, texts, theme::DANGER_TEXT};
use crate::{
    color::Format,
    export::{Export, Sheet},
    files::File,
};
use anyhow::{Context as _, bail};
use gpui_kit::{
    Anchor, AppContext, ClipboardItem, Context, Entity, EventEmitter, IntoElement, ParentElement,
    Render, SharedString, Styled, TestSupportExt, Window,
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
use std::path::PathBuf;

/// Ce qui vient d'aboutir, à annoncer.
pub enum ExportEvent {
    Copied,
    Saved,
}

pub struct ExportView {
    sheet: Sheet,
    format: Format,
    kind: Export,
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
        let name = self.sheet.slug();
        let name = name.as_deref().unwrap_or("colorsteps");
        let suggested = format!("{name}.{}", file.extension());
        let path = cx.prompt_for_new_path(&folder, Some(&suggested));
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
            .child(
                h_flex()
                    .gap_2()
                    .justify_end()
                    .when_some(self.error.clone(), |this, error| {
                        this.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_sm()
                                .text_color(rgb(DANGER_TEXT))
                                .child(error),
                        )
                    })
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

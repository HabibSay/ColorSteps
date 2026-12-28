//! Les nouveautés : pendant une mise à jour, après, ou depuis « À propos ».

use super::{Language, Workspace, texts};
use crate::changelog::{self, Notes};
use gpui_kit::{
    App, Context, Entity, ParentElement, StyleRefinement, Styled, TestSupportExt, Window,
    component::{WindowExt, h_flex, text::TextView},
    div,
    prelude::*,
    px, transparent_black,
};
use semver::Version;

impl Workspace {
    /// À l'ouverture : montre ce qu'apporte une version installée depuis la
    /// dernière fois, sauf si on l'a déjà lu en la téléchargeant.
    pub fn show_news(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Une première installation n'a rien à comparer.
        if !self.returning {
            return;
        }
        let mut news = changelog::history();
        let current = changelog::current();
        news.retain(|(version, _)| {
            // Avant la 1.5.0, la session ne disait pas quelle version l'avait écrite.
            let newer = match &self.last_version {
                Some(last) => version > last,
                None => *version == current,
            };
            newer && self.news_read.as_ref() != Some(version)
        });
        if news.is_empty() {
            return;
        }
        // La fenêtre n'accepte de dialogue qu'une fois construite.
        cx.defer_in(window, move |this, window, cx| {
            open(news, false, window, cx);
            this.save();
        });
    }

    /// Montre les nouveautés de la version qu'on télécharge.
    pub(super) fn show_update_news(
        &mut self,
        version: Version,
        notes: Notes,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if notes.is_empty() || window.has_active_dialog(cx) {
            return;
        }
        self.news_read = Some(version.clone());
        open(vec![(version, notes)], true, window, cx);
    }
}

/// Toutes les versions, pour les relire.
pub fn open_history(window: &mut Window, cx: &mut App) {
    open_with(
        texts(cx).news.into(),
        join(&changelog::history(), cx),
        None,
        window,
        cx,
    );
}

fn open(
    news: Vec<(Version, Notes)>,
    updating: bool,
    window: &mut Window,
    cx: &mut Context<Workspace>,
) {
    let texts = texts(cx);
    let (title, text) = match &news[..] {
        [(version, notes)] => (
            (texts.news_of)(&version.to_string()),
            pick(notes, cx).into(),
        ),
        _ => (texts.news.into(), join(&news, cx)),
    };
    let workspace = updating.then(|| cx.entity());
    open_with(title, text, workspace, window, cx);
}

fn pick<'a>(notes: &'a Notes, cx: &App) -> &'a str {
    match cx.global() {
        Language::English => &notes.english,
        Language::French => &notes.french,
    }
}

fn join(news: &[(Version, Notes)], cx: &App) -> String {
    news.iter()
        .map(|(version, notes)| format!("## Version {version}\n\n{}\n\n", pick(notes, cx)))
        .collect()
}

/// `workspace` ajoute le bouton de mise à jour, avec son avancement.
fn open_with(
    title: String,
    text: String,
    workspace: Option<Entity<Workspace>>,
    window: &mut Window,
    cx: &mut App,
) {
    window.open_dialog(cx, move |dialog, _, cx| {
        let button = workspace.as_ref().and_then(|workspace| {
            workspace.update(cx, |this, cx| this.update_button("news-update", cx))
        });
        dialog
            .title(title.clone())
            .w(px(560.))
            .child(
                div()
                    .id("news")
                    .test_support()
                    .aria_label(text.clone())
                    .pt_2()
                    .text_sm()
                    .child(
                        TextView::markdown("news-text", text.clone())
                            // Le fond des codes tomberait trop bas sous les lettres.
                            .inline_code_style(StyleRefinement::default().bg(transparent_black())),
                    ),
            )
            .when_some(button, |this, button| {
                this.footer(h_flex().justify_end().child(button))
            })
    });
}

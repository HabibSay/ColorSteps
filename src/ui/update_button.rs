//! Bouton de mise à jour, présent dans la barre de titre seulement quand une
//! version plus récente existe.

use super::{Workspace, texts};
use crate::update::{Installed, Update, Updates};
use futures::{StreamExt, channel::mpsc};
use gpui_kit::{
    Context, IntoElement, Styled, Window,
    component::{
        Sizable,
        button::{Button, ButtonVariants},
    },
    prelude::*,
};
use std::{path::PathBuf, sync::Arc};

/// Une version à installer, et où l'on en est.
pub(super) struct Offer {
    updates: Arc<Updates>,
    update: Update,
    stage: Stage,
}

#[derive(Clone)]
enum Stage {
    Available,
    Downloading(u8),
    /// Téléchargée : la personne choisit quand redémarrer.
    Ready(PathBuf),
    Installing,
    /// Il reste le site, pour l'installer à la main.
    Failed,
}

impl Workspace {
    /// Cherche une version plus récente, sans rien dire en cas d'échec : on est
    /// peut-être simplement hors ligne. `updates` est appelé hors du fil principal.
    pub fn look_for_update(
        &mut self,
        updates: impl FnOnce() -> Option<Updates> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    let updates = updates()?;
                    match updates.latest() {
                        Ok(update) => update.map(|update| (updates, update)),
                        Err(error) => {
                            eprintln!("recherche de mise à jour : {error:#}");
                            None
                        }
                    }
                })
                .await;
            if let Some((updates, update)) = found {
                _ = this.update(cx, |this, cx| {
                    this.offer = Some(Offer {
                        updates: Arc::new(updates),
                        update,
                        stage: Stage::Available,
                    });
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn set_stage(&mut self, stage: Stage, cx: &mut Context<Self>) {
        if let Some(offer) = &mut self.offer {
            offer.stage = stage;
            cx.notify();
        }
    }

    fn update_failed(&mut self, error: &anyhow::Error, cx: &mut Context<Self>) {
        eprintln!("mise à jour : {error:#}");
        self.set_stage(Stage::Failed, cx);
        self.say(texts(cx).update_failed.into(), None, cx);
    }

    /// Un clic : passe à l'étape suivante.
    fn advance_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.offer.as_ref().map(|offer| offer.stage.clone()) {
            Some(Stage::Available) => {
                self.download_update(window, cx);
            }
            Some(Stage::Ready(file)) => self.install_update(file, cx),
            Some(Stage::Failed) => cx.open_url(texts(cx).download_url),
            Some(Stage::Downloading(_) | Stage::Installing) | None => {}
        }
    }

    fn download_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(offer) = &self.offer else { return };
        let (updates, update) = (offer.updates.clone(), offer.update.clone());
        // De quoi lire en attendant.
        self.show_update_news(update.version.clone(), update.notes.clone(), window, cx);
        self.set_stage(Stage::Downloading(0), cx);
        let (sender, mut percents) = mpsc::unbounded();
        let download = cx.background_executor().spawn(async move {
            updates.download(&update, |percent| _ = sender.unbounded_send(percent))
        });
        cx.spawn(async move |this, cx| {
            while let Some(percent) = percents.next().await {
                _ = this.update(cx, |this, cx| {
                    this.set_stage(Stage::Downloading(percent), cx);
                });
            }
            let downloaded = download.await;
            _ = this.update(cx, |this, cx| match downloaded {
                Ok(file) => this.set_stage(Stage::Ready(file), cx),
                Err(error) => this.update_failed(&error, cx),
            });
        })
        .detach();
    }

    fn install_update(&mut self, file: PathBuf, cx: &mut Context<Self>) {
        let Some(offer) = &self.offer else { return };
        let updates = offer.updates.clone();
        self.set_stage(Stage::Installing, cx);
        // L'installateur Windows peut fermer l'application avant elle-même.
        self.save();
        cx.spawn(async move |this, cx| {
            let again = file.clone();
            let installed = cx
                .background_executor()
                .spawn(async move { updates.install(&file) })
                .await;
            _ = this.update(cx, |this, cx| match installed {
                Ok(Installed::Relaunch(path)) => {
                    cx.set_restart_path(path);
                    cx.restart();
                }
                Ok(Installed::Quit) => cx.quit(),
                Ok(Installed::Declined) => this.set_stage(Stage::Ready(again), cx),
                Err(error) => this.update_failed(&error, cx),
            });
        })
        .detach();
    }

    pub(super) fn update_button(
        &self,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let Offer { update, stage, .. } = self.offer.as_ref()?;
        let texts = texts(cx);
        let version = update.version.to_string();
        let label = match stage {
            Stage::Available => (texts.update_to)(&version),
            Stage::Downloading(percent) => (texts.downloading)(*percent),
            Stage::Ready(_) => texts.restart_to_update.into(),
            Stage::Installing => texts.installing.into(),
            Stage::Failed => (texts.download_version)(&version),
        };
        let busy = matches!(stage, Stage::Downloading(_) | Stage::Installing);
        Some(
            Button::new(id)
                .xsmall()
                .px_2()
                .map(|this| if busy { this.ghost() } else { this.primary() })
                .label(label)
                .tooltip((texts.new_version)(&version))
                .on_click(cx.listener(|this, _, window, cx| this.advance_update(window, cx))),
        )
    }
}

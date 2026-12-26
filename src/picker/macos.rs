//! `NSColorSampler`, la loupe du système.

use crate::color::Rgb;
use anyhow::Context as _;
use block2::RcBlock;
use futures::channel::oneshot;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSColor, NSColorSampler, NSColorSpace};
use std::{cell::Cell, ptr::NonNull};

pub async fn pick() -> anyhow::Result<Option<Rgb>> {
    MainThreadMarker::new().context("la pipette doit s'ouvrir depuis le fil principal")?;
    let (sender, picked) = oneshot::channel();
    let sender = Cell::new(Some(sender));
    // Le système rappelle ce bloc une seule fois, avec `nil` si l'on renonce.
    let done = RcBlock::new(move |color: *mut NSColor| {
        // SAFETY: AppKit passe `nil` ou une couleur valide pendant l'appel.
        let color = NonNull::new(color).map(|color| unsafe { color.as_ref() });
        if let Some(sender) = sender.take() {
            _ = sender.send(color.and_then(srgb));
        }
    });
    let sampler = NSColorSampler::new();
    // SAFETY: le bloc a la signature attendue et vit jusqu'à la réponse.
    unsafe { sampler.showSamplerWithSelectionHandler(&done) };
    Ok(picked.await.unwrap_or(None))
}

/// Convertit depuis l'espace de l'écran, souvent plus large que sRGB.
fn srgb(color: &NSColor) -> Option<Rgb> {
    let color = color.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())?;
    Some(Rgb::from_unit(
        color.redComponent(),
        color.greenComponent(),
        color.blueComponent(),
    ))
}

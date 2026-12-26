//! Pipette : prélève la couleur d'un pixel n'importe où à l'écran.
//!
//! macOS et Linux fournissent leur propre pipette. Windows n'en a pas : la
//! nôtre fige l'écran dans une fenêtre et y promène une loupe.

use crate::color::Rgb;

#[cfg_attr(target_os = "linux", path = "linux.rs")]
#[cfg_attr(target_os = "macos", path = "macos.rs")]
#[cfg_attr(target_os = "windows", path = "windows.rs")]
mod system;

#[cfg(any(target_os = "windows", test))]
mod lens;

/// Laisse l'utilisateur choisir un pixel. `None` s'il renonce.
///
/// À attendre depuis le fil principal : macOS l'exige.
pub async fn pick() -> anyhow::Result<Option<Rgb>> {
    system::pick().await
}

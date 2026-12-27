//! Adobe n'a pas de version pour Linux.

use super::{App, Refusal};

pub fn is_installed(_: App) -> bool {
    false
}

pub fn run(app: App, _: &str) -> Result<String, Refusal> {
    Err(anyhow::anyhow!("{} n'existe pas pour ce système", app.name()).into())
}

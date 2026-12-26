//! Icônes et polices embarquées.

use gpui_kit::{AssetSource, Result, SharedString, assets::icon_assets};
use std::borrow::Cow;

icon_assets!(
    Extra,
    [
        ArrowDownUp,
        ArrowLeft,
        ArrowRight,
        CircleQuestionMark,
        CopyPlus,
        FileDown,
        Github,
        Heart,
        Info,
        Lock,
        LockOpen,
        Mail,
        Pencil,
        Pipette,
        Plus,
        Save,
        Shuffle,
        SwatchBook,
        Trash,
    ]
);

/// Le logo, en couleurs.
pub(super) const LOGO: &str = "logo.svg";
/// Absent de Lucide, qui a retiré les marques.
pub(super) const LINKEDIN: &str = "linkedin.svg";

/// Les icônes de l'application et celles des composants.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let own: &[u8] = match path {
            LOGO => include_bytes!("../../assets/icon.svg"),
            LINKEDIN => include_bytes!("../../assets/linkedin.svg"),
            _ => {
                return match Extra.load(path)? {
                    Some(icon) => Ok(Some(icon)),
                    None => gpui_kit::assets::Assets.load(path),
                };
            }
        };
        Ok(Some(Cow::Borrowed(own)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = Extra.list(path)?;
        paths.extend(gpui_kit::assets::Assets.list(path)?);
        Ok(paths)
    }
}

pub(super) fn fonts() -> Vec<Cow<'static, [u8]>> {
    [
        &include_bytes!("../../assets/fonts/Inter_400Regular.ttf")[..],
        include_bytes!("../../assets/fonts/Inter_500Medium.ttf"),
        include_bytes!("../../assets/fonts/Inter_600SemiBold.ttf"),
        include_bytes!("../../assets/fonts/Archivo_800ExtraBold.ttf"),
    ]
    .map(Cow::Borrowed)
    .to_vec()
}

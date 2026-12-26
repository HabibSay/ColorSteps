//! Couleurs, polices et rayons de l'application.

use super::assets;
use crate::color::Rgb;
use gpui_kit::{
    App, FontWeight, Hsla, Rgba, Styled,
    component::{Theme, ThemeMode},
    px, rgb,
};

/// Police des codes et des titres.
const DISPLAY: &str = "Archivo";

pub const DANGER_TEXT: u32 = 0xFF8A97;

pub fn paint(color: Rgb) -> Rgba {
    rgb(color.to_u32())
}

pub trait Display: Styled + Sized {
    fn display(self) -> Self {
        self.font_family(DISPLAY)
            .font_weight(FontWeight::EXTRA_BOLD)
    }
}

impl<T: Styled> Display for T {}

pub fn apply(cx: &mut App) {
    if let Err(error) = cx.text_system().add_fonts(assets::fonts()) {
        eprintln!("polices embarquées illisibles : {error:#}");
    }
    gpui_kit::component::set_locale("fr");
    Theme::change(ThemeMode::Dark, None, cx);
    Theme::update(cx, |theme| {
        let hex = |value: u32| Hsla::from(rgb(value));
        let (background, elevated, raised) = (hex(0x16181F), hex(0x1F222C), hex(0x2F3442));
        let (foreground, muted, border) = (hex(0xF4F5F7), hex(0x9AA0AE), hex(0x2A2E3A));
        let accent = hex(0x4C8DDD);

        theme.font_family = "Inter".into();
        theme.radius = px(6.);
        theme.radius_lg = px(12.);

        let colors = &mut theme.colors;
        colors.background = background;
        colors.foreground = foreground;
        colors.border = border;
        colors.input = border;
        colors.ring = accent;
        colors.caret = foreground;
        colors.selection = accent.opacity(0.4);
        colors.muted = elevated;
        colors.muted_foreground = muted;
        colors.accent = raised;
        colors.accent_foreground = foreground;
        colors.popover = elevated;
        colors.popover_foreground = foreground;
        colors.title_bar = background;
        colors.title_bar_border = border;
        colors.slider_bar = accent;
        colors.slider_thumb = foreground;
        colors.overlay = gpui_kit::black().opacity(0.6);

        // Texte sombre sur l'accent : 5,3:1, contre 3,4:1 pour du blanc.
        colors.primary = accent;
        colors.primary_hover = hex(0x6AA2E6);
        colors.primary_active = hex(0x3F7DCB);
        colors.primary_foreground = background;
        colors.button_primary = colors.primary;
        colors.button_primary_hover = colors.primary_hover;
        colors.button_primary_active = colors.primary_active;
        colors.button_primary_foreground = colors.primary_foreground;

        colors.secondary = elevated;
        colors.secondary_hover = raised;
        colors.secondary_active = border;
        colors.secondary_foreground = foreground;
        colors.button_secondary = colors.secondary;
        colors.button_secondary_hover = colors.secondary_hover;
        colors.button_secondary_active = colors.secondary_active;
        colors.button_secondary_foreground = colors.secondary_foreground;

        colors.danger = hex(0xC91F37);
        colors.success = hex(0x2ECC71);
    });
}

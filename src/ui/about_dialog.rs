//! « À propos » : la version, l'auteur et de quoi le joindre.

use super::{
    assets::{LINKEDIN, LOGO},
    news_dialog, texts,
    theme::Display,
};
use gpui_kit::{
    App, IntoElement, ParentElement, SharedString, Styled, TestSupportExt, Window,
    assets::IconName,
    component::{
        ActiveTheme, Icon, Sizable, WindowExt,
        button::{Button, ButtonVariants},
        h_flex, v_flex,
    },
    div, img,
    prelude::*,
    px,
};

/// Icône, texte affiché, adresse ouverte.
fn links() -> [(Icon, &'static str, &'static str); 3] {
    [
        (
            Icon::new(IconName::Github),
            "github.com/HabibSay",
            "https://github.com/HabibSay",
        ),
        (
            Icon::empty().path(LINKEDIN),
            "linkedin.com/in/habib-sayegh",
            "https://linkedin.com/in/habib-sayegh",
        ),
        (
            Icon::new(IconName::Mail),
            "habibsayegh7@gmail.com",
            "mailto:habibsayegh7@gmail.com",
        ),
    ]
}

pub fn open(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, _, cx| {
        dialog.title(texts(cx).about).w(px(400.)).child(about(cx))
    });
}

fn about(cx: &App) -> impl IntoElement + use<> {
    let texts = texts(cx);
    let muted = cx.theme().muted_foreground;
    v_flex()
        .id("about")
        .test_support()
        .gap_5()
        .pt_3()
        .child(
            h_flex()
                .gap_4()
                .child(img(LOGO).size(px(64.)).flex_none())
                .child(
                    v_flex()
                        .gap_1()
                        .child(div().display().text_size(px(24.)).child("ColorSteps"))
                        .child(
                            div()
                                .text_sm()
                                .text_color(muted)
                                .child(concat!("Version ", env!("CARGO_PKG_VERSION"))),
                        ),
                )
                .child(
                    Button::new("about-news")
                        .ml_auto()
                        .small()
                        .label(texts.news)
                        .on_click(|_, window, cx| {
                            window.close_dialog(cx);
                            news_dialog::open_history(window, cx);
                        }),
                ),
        )
        .child(
            v_flex()
                .gap_2()
                .child(div().text_sm().child(texts.developed_by))
                .child(
                    // Aligne les icônes sur le texte au-dessus.
                    v_flex().ml(px(-8.)).items_start().children(links().map(
                        |(icon, text, url)| {
                            Button::new(SharedString::from(text))
                                .ghost()
                                .small()
                                .icon(icon)
                                .label(text)
                                .on_click(move |_, _, cx| cx.open_url(url))
                        },
                    )),
                ),
        )
        .child(div().text_xs().text_color(muted).child(texts.copyright))
}

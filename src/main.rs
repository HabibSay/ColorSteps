#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use colorsteps::{
    session::Session,
    ui::{self, Quit, Workspace, assets::Assets},
};
use gpui_kit::{
    AppContext, Menu, MenuItem, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions,
    component::TitleBar, px, size,
};

fn main() {
    gpui_kit::application().with_assets(Assets).run(|cx| {
        gpui_kit::init(cx);
        ui::init(cx);
        cx.set_menus(vec![Menu {
            name: "ColorSteps".into(),
            items: vec![MenuItem::action("Quitter ColorSteps", Quit)],
            disabled: false,
        }]);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(1000.), px(720.)), cx)),
            window_min_size: Some(size(px(760.), px(500.))),
            app_id: Some("colorsteps".into()),
            // Sous Linux, demande au bureau de nous laisser la barre de titre.
            window_decorations: Some(WindowDecorations::Client),
            titlebar: Some(TitlebarOptions {
                title: Some("ColorSteps".into()),
                ..TitleBar::title_bar_options()
            }),
            ..TitleBar::window_options()
        };
        let window = gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| Workspace::new(Session::default_path(), window, cx))
        });
        cx.spawn(async move |cx| {
            // Sans fenêtre, l'application tournerait sans que rien ne le montre.
            if let Err(error) = window.await {
                eprintln!("fenêtre impossible à ouvrir : {error:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.activate(true);
    });
}

//! L'interface, pilotée comme par un utilisateur : clics et clavier.

use colorsteps::{
    color::{Format, Rgb},
    files::File,
    palette::StepKind,
    session::Session,
    ui::{self, Language, Workspace},
};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point,
    TestAppContext, Window, component::Root, point, px, size, test::TestWindowExt,
};
use std::path::{Path, PathBuf};

struct Bench {
    window: AnyWindowHandle,
    session: PathBuf,
    _folder: tempfile::TempDir,
}

impl Bench {
    fn new(cx: &mut TestAppContext) -> Self {
        Self::with_session(Session::default(), cx)
    }

    fn with_session(session: Session, cx: &mut TestAppContext) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("session.json");
        session.save(&path).unwrap();
        let window = open(&path, cx);
        Self {
            window,
            session: path,
            _folder: folder,
        }
    }

    fn act<R>(&self, cx: &mut TestAppContext, act: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let result = cx
            .update_window(self.window, |_, window, cx| {
                window.render_frame(cx);
                act(window, cx)
            })
            .unwrap();
        cx.run_until_parked();
        result
    }

    fn click(&self, id: &'static str, cx: &mut TestAppContext) {
        self.act(cx, |window, cx| window.click(id, cx));
    }

    fn click_band(&self, index: usize, cx: &mut TestAppContext) {
        self.act(cx, |window, cx| window.click(("band", index), cx));
    }

    fn press(&self, key: &str, cx: &mut TestAppContext) {
        self.act(cx, |window, cx| window.press(key, cx));
    }

    /// Codes affichés, une entrée par bande.
    fn codes(&self, cx: &mut TestAppContext) -> Vec<String> {
        self.act(cx, |window, _| {
            (0usize..)
                .map_while(|index| window.try_find(("band", index)))
                .map(|band| band.label().unwrap().to_owned())
                .collect()
        })
    }

    fn selected(&self, cx: &mut TestAppContext) -> Option<usize> {
        self.act(cx, |window, _| {
            (0usize..)
                .map_while(|index| window.try_find(("band", index)))
                .position(|band| band.selected() == Some(true))
        })
    }

    fn shows(&self, id: &'static str, cx: &mut TestAppContext) -> bool {
        self.act(cx, |window, _| window.try_find(id).is_some())
    }

    /// Remplace le texte d'un champ.
    fn retype(&self, id: &'static str, text: &str, cx: &mut TestAppContext) {
        self.click(id, cx);
        self.press(SELECT_ALL, cx);
        self.act(cx, |window, cx| window.input(text, cx));
    }

    /// La session telle qu'elle est enregistrée après le délai prévu.
    fn saved(&self, cx: &mut TestAppContext) -> Session {
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
        Session::load(&self.session)
    }
}

const SELECT_ALL: &str = if cfg!(target_os = "macos") {
    "cmd-a"
} else {
    "ctrl-a"
};
const UNDO: &str = if cfg!(target_os = "macos") {
    "cmd-z"
} else {
    "ctrl-z"
};
const REDO: &str = if cfg!(target_os = "macos") {
    "cmd-shift-z"
} else {
    "ctrl-shift-z"
};

fn open(session: &Path, cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.update(|cx| {
        gpui_kit::init(cx);
        ui::init(Language::French, cx);
        cx.set_reduce_motion(true);
    });
    let session = session.to_owned();
    cx.open_window(size(px(980.), px(680.)), move |window, cx| {
        let view = cx.new(|cx| Workspace::new(Some(session), window, cx));
        Root::new(view, window, cx)
    })
    .into()
}

fn clipboard(cx: &mut TestAppContext) -> String {
    cx.read_from_clipboard()
        .and_then(|item| item.text())
        .unwrap_or_default()
}

#[gpui_kit::test]
fn clicking_a_band_copies_its_code(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let codes = bench.codes(cx);
    assert_eq!(codes.len(), 10);
    assert_eq!((&*codes[0], &*codes[9]), ("#0EBEFF", "#FF42B3"));

    bench.click_band(4, cx);
    assert_eq!(clipboard(cx), codes[4]);
    assert_eq!(bench.selected(cx), Some(4));
    assert!(bench.shows("toast", cx));
}

#[gpui_kit::test]
fn the_toast_leaves_by_itself(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.click_band(0, cx);
    assert!(bench.shows("toast", cx));
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(4));
    cx.run_until_parked();
    assert!(!bench.shows("toast", cx));
}

#[gpui_kit::test]
fn an_unfinished_color_changes_nothing(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let before = bench.codes(cx);
    bench.retype("from-text", "#zz", cx);
    assert_eq!(bench.codes(cx), before);

    // En sortant du champ, la dernière couleur valide revient.
    bench.press("enter", cx);
    let text = bench.act(cx, |window, _| {
        window.find("from-text").value().map(str::to_owned)
    });
    assert_eq!(text.as_deref(), Some("#0EBEFF"));
}

#[gpui_kit::test]
fn typing_a_color_updates_the_ramp(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.retype("from-text", "rgb(255 0 0)", cx);
    assert_eq!(bench.codes(cx)[0], "#FF0000");
}

/// Bouton enfoncé, déplacé ou relâché en un point de la fenêtre.
fn mouse(event: impl gpui_kit::InputEvent, bench: &Bench, cx: &mut TestAppContext) {
    let event = event.to_platform_input();
    bench.act(cx, |window, cx| window.dispatch_event(event, cx));
}

#[gpui_kit::test]
fn dragging_the_picker_follows_the_mouse_until_it_is_released(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.click("from-swatch", cx);
    let shade = bench.act(cx, |window, _| window.find("shade").bounds());
    let outside = shade.bottom_right() + point(px(80.), px(80.));
    bench.act(cx, |window, cx| window.drag(shade.center(), outside, cx));
    assert_eq!(bench.codes(cx)[0], "#000000");

    mouse(moved(shade.center(), None), &bench, cx);
    assert_eq!(bench.codes(cx)[0], "#000000");
}

#[gpui_kit::test]
fn closing_the_picker_mid_drag_lets_go_of_it(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    // Ouvert au clavier : le relâchement d'un clic suffirait à lâcher prise.
    let focused = (0..20).any(|_| {
        bench.press("tab", cx);
        bench.act(cx, |window, _| window.find("from-swatch").focused()) == Some(true)
    });
    assert!(focused);
    bench.press("enter", cx);
    let shade = bench.act(cx, |window, _| window.find("shade").bounds());
    mouse(
        MouseDownEvent {
            button: MouseButton::Left,
            position: shade.center(),
            click_count: 1,
            ..Default::default()
        },
        &bench,
        cx,
    );
    let picked = bench.codes(cx);
    bench.press("escape", cx);
    assert!(!bench.shows("shade", cx));

    bench.press("enter", cx);
    assert!(bench.shows("shade", cx));
    mouse(moved(shade.bottom_right(), None), &bench, cx);
    assert_eq!(bench.codes(cx), picked);
}

fn moved(position: Point<Pixels>, pressed_button: Option<MouseButton>) -> MouseMoveEvent {
    MouseMoveEvent {
        position,
        pressed_button,
        ..Default::default()
    }
}

#[gpui_kit::test]
fn the_same_key_opens_and_closes_the_help(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    for key in ["?", "f1"] {
        bench.press(key, cx);
        assert!(bench.shows("shortcuts", cx), "{key} ouvre");
        bench.press(key, cx);
        assert!(!bench.shows("shortcuts", cx), "{key} ferme");
    }
}

#[gpui_kit::test]
fn the_heart_opens_the_support_page(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.click("support", cx);
    assert_eq!(
        cx.opened_url().as_deref(),
        Some("https://github.com/HabibSay/ColorSteps/blob/main/README.fr.md#soutenir-le-projet")
    );
}

#[gpui_kit::test]
fn about_leads_to_the_author(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.click("about", cx);
    for link in ["github.com/HabibSay", "linkedin.com/in/habib-sayegh"] {
        bench.click(link, cx);
        assert_eq!(cx.opened_url().unwrap(), format!("https://{link}"));
    }
}

#[gpui_kit::test]
fn letters_typed_in_a_field_are_not_shortcuts(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let before = bench.codes(cx);
    bench.click_band(2, cx);
    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string("intact".into()));

    bench.click("from-text", cx);
    for key in ["c", "x", "l"] {
        bench.press(key, cx);
    }
    assert_eq!(bench.codes(cx), before);
    assert_eq!(clipboard(cx), "intact");
}

#[gpui_kit::test]
fn the_keyboard_walks_copies_and_swaps(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let codes = bench.codes(cx);
    bench.press("up", cx);
    assert_eq!(bench.selected(cx), Some(9));
    bench.press("up", cx);
    bench.press("c", cx);
    assert_eq!(clipboard(cx), codes[8]);
    bench.press("down", cx);
    bench.press("down", cx);
    bench.press("enter", cx);
    assert_eq!(clipboard(cx), codes[9]);
    bench.press("escape", cx);
    assert_eq!(bench.selected(cx), None);

    bench.press("x", cx);
    let swapped = bench.codes(cx);
    assert_eq!((&swapped[0], &swapped[9]), (&codes[9], &codes[0]));
}

#[gpui_kit::test]
fn lock_undo_and_redo_from_the_keyboard(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let locked = |bench: &Bench, cx: &mut TestAppContext| {
        bench.saved(cx).palette.ramp()[3].kind == StepKind::Locked
    };
    bench.click_band(3, cx);
    bench.press("l", cx);
    assert!(locked(&bench, cx));
    bench.press(UNDO, cx);
    assert!(!locked(&bench, cx));
    bench.press(REDO, cx);
    assert!(locked(&bench, cx));
}

#[gpui_kit::test]
fn a_lock_survives_a_new_second_color(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let kept = bench.codes(cx)[4].clone();
    bench.click_band(4, cx);
    bench.press("l", cx);
    bench.retype("to-text", "#00FF00", cx);
    let codes = bench.codes(cx);
    assert_eq!((&codes[4], &*codes[9]), (&kept, "#00FF00"));
}

#[gpui_kit::test]
fn the_step_slider_moves_with_the_keyboard(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    // Tab jusqu'au curseur, reconnu à ce que la flèche ajoute une étape.
    let reached = (0..20).any(|_| {
        bench.press("tab", cx);
        bench.press("right", cx);
        bench.codes(cx).len() == 11
    });
    assert!(reached);
    bench.press("end", cx);
    assert_eq!(bench.codes(cx).len(), 17);
    bench.press("home", cx);
    assert_eq!(bench.codes(cx).len(), 3);
}

#[gpui_kit::test]
fn the_panel_hides_and_the_choice_is_saved(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    assert!(bench.shows("controls", cx));
    bench.click("toggle-panel", cx);
    assert!(!bench.shows("controls", cx));
    assert!(!bench.saved(cx).panel_open);
}

#[gpui_kit::test]
fn a_harmony_swatch_sets_the_second_color(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.click("Complementary-0", cx);
    let expected = colorsteps::color::Harmony::Complementary.of(Rgb::from_u32(0x0EBEFF))[0];
    assert_eq!(bench.codes(cx)[9], expected.hex());
}

#[gpui_kit::test]
fn formats_change_every_code(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.click("format-RGB", cx);
    assert_eq!(bench.codes(cx)[0], "rgb(14, 190, 255)");
    assert_eq!(bench.saved(cx).format, Format::Rgb);

    // Recliquer sur le choix en cours ne doit pas le vider.
    bench.click("format-RGB", cx);
    assert_eq!(bench.codes(cx)[0], "rgb(14, 190, 255)");
}

#[gpui_kit::test]
fn export_copies_exactly_what_it_shows(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.click("export", cx);
    for kind in [
        "export-kind-CSS",
        "export-kind-Tailwind 4",
        "export-kind-SVG",
    ] {
        bench.click(kind, cx);
        let shown = bench.act(cx, |window, _| {
            window.find("export-text").label().unwrap().to_owned()
        });
        bench.click("export-copy", cx);
        assert_eq!(clipboard(cx), shown, "{kind}");
        assert!(shown.contains("#0EBEFF"), "{kind}");
    }
}

#[gpui_kit::test]
fn the_save_menu_writes_every_kind_of_file(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let folder = tempfile::tempdir().unwrap();
    let colors = Session::default().palette.colors();
    for (place, file) in File::ALL.into_iter().enumerate() {
        bench.click("export", cx);
        bench.click("export-save", cx);
        for _ in 0..=place {
            bench.press("down", cx);
        }
        bench.press("enter", cx);
        // Un nom tapé sans extension.
        cx.simulate_new_path_selection(|_| Some(folder.path().join("test")));
        cx.run_until_parked();
        let path = folder.path().join("test").with_extension(file.extension());
        assert_eq!(
            std::fs::read(path).unwrap(),
            file.write(&colors).unwrap(),
            "{file:?}"
        );
        assert!(!bench.shows("export-text", cx), "{file:?}");
    }
}

#[gpui_kit::test]
fn the_window_reopens_as_it_was_left(cx: &mut TestAppContext) {
    let mut session = Session::default();
    session.palette.set_steps(5);
    session.palette.toggle_lock(2);
    session.format = Format::Hsl;
    let bench = Bench::with_session(session.clone(), cx);
    let codes = bench.codes(cx);
    assert_eq!(codes.len(), 5);
    assert!(codes[0].starts_with("hsl("));

    // Fermer sans attendre enregistre quand même.
    bench.press("x", cx);
    session.palette.swap();
    cx.update_window(bench.window, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    assert_eq!(Session::load(&bench.session), session);
}

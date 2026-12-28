//! L'interface, pilotée comme par un utilisateur : clics et clavier.

use colorsteps::{
    adobe::{App as DesignApp, Refusal},
    changelog,
    color::{Format, Rgb},
    export::Sheet,
    files::File,
    library::{Content, Library},
    palette::{Palette, StepKind},
    session::Session,
    swatches::Swatches,
    ui::{self, DesignApps, Language, Workspace},
};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point,
    TestAppContext, Window, component::Root, point, px, size, test::TestWindowExt,
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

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

    /// Texte d'un élément, s'il est affiché.
    fn label(&self, id: &'static str, cx: &mut TestAppContext) -> Option<String> {
        self.act(cx, |window, _| {
            let element = window.try_find(id)?;
            Some(element.label().unwrap().to_owned())
        })
    }

    /// Enregistre le dégradé à l'écran sous un nouveau nom.
    fn save_as(&self, name: &str, cx: &mut TestAppContext) {
        self.press(MY_COLORS, cx);
        self.retype("entry-name", name, cx);
        self.click("entry-save", cx);
    }

    /// Clique sur une ligne de « Mes couleurs », ou sur l'un de ses boutons.
    fn click_row(&self, id: &'static str, place: usize, cx: &mut TestAppContext) {
        self.act(cx, |window, cx| window.click((id, place), cx));
    }

    /// Le « + » d'une bande, visible une fois la bande active.
    fn keep(&self, index: usize, cx: &mut TestAppContext) {
        self.click_band(index, cx);
        self.click_row("keep", index, cx);
    }

    /// Les noms enregistrés sur le disque.
    fn names(&self) -> Vec<String> {
        self.entries::<Palette>()
    }

    fn entries<T: Content>(&self) -> Vec<String> {
        let library = Library::<T>::load(self.session.parent());
        let entries = library.entries().iter();
        entries.map(|entry| entry.name.clone()).collect()
    }

    /// Les codes de la palette, avec le nom de leur couleur.
    fn swatches(&self, cx: &mut TestAppContext) -> Vec<String> {
        let swatches = self.saved(cx).swatches;
        let swatches = swatches.all().iter();
        swatches
            .map(|swatch| match (&*swatch.name, swatch.color.hex()) {
                ("", code) => code,
                (name, code) => format!("{name} {code}"),
            })
            .collect()
    }

    /// Ouvre la bulle d'une couleur de la palette.
    fn click_swatch(&self, code: &str, cx: &mut TestAppContext) {
        let id = usize::from_str_radix(&code[1..], 16).unwrap();
        self.click_row("palette-swatch", id, cx);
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
const SAVE: &str = if cfg!(target_os = "macos") {
    "cmd-s"
} else {
    "ctrl-s"
};
const MY_COLORS: &str = if cfg!(target_os = "macos") {
    "cmd-o"
} else {
    "ctrl-o"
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
    let copied = format!("{} copié", codes[4]);
    assert_eq!(bench.label("toast", cx).unwrap(), copied);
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
        // Annoncé par-dessus la fenêtre d'export, qui reste ouverte.
        assert_eq!(bench.label("toast", cx).unwrap(), "Code copié");
        assert!(bench.shows("export-text", cx));
    }
}

#[gpui_kit::test]
fn the_save_menu_writes_every_kind_of_file(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let folder = tempfile::tempdir().unwrap();
    let sheet = Sheet::of_gradient(&Palette::default(), "");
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
            file.write(&sheet).unwrap(),
            "{file:?}"
        );
        assert!(!bench.shows("export-text", cx), "{file:?}");
        assert_eq!(bench.label("toast", cx).unwrap(), "Fichier enregistré");
    }
}

/// Remplace les logiciels Adobe de l'ordinateur. Rend ce qu'ils ont reçu.
fn install(
    apps: &[DesignApp],
    answer: fn() -> Result<(), Refusal>,
    cx: &mut TestAppContext,
) -> Arc<Mutex<Vec<(DesignApp, String, usize)>>> {
    let received = Arc::new(Mutex::new(Vec::new()));
    let log = received.clone();
    let apps = DesignApps {
        installed: apps.to_vec(),
        open: Arc::new(move |app, sheet: &Sheet| {
            let entry = (app, sheet.name.clone(), sheet.colors.len());
            log.lock().unwrap().push(entry);
            answer()
        }),
    };
    cx.update(|cx| cx.set_global(apps));
    received
}

#[gpui_kit::test]
fn one_click_sends_the_colors_to_the_only_adobe_app(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let received = install(&[DesignApp::Illustrator], || Ok(()), cx);
    bench.save_as("Océan", cx);
    bench.click("export", cx);
    bench.click("export-open", cx);
    assert_eq!(
        *received.lock().unwrap(),
        [(DesignApp::Illustrator, "Océan".to_owned(), 10)]
    );
    assert!(!bench.shows("export-text", cx));
    assert_eq!(
        bench.label("toast", cx).unwrap(),
        "Couleurs ajoutées dans Illustrator"
    );
}

#[gpui_kit::test]
fn a_menu_chooses_between_two_adobe_apps(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let received = install(&DesignApp::ALL, || Ok(()), cx);
    for (place, app) in DesignApp::ALL.into_iter().enumerate() {
        bench.click("export", cx);
        bench.click("export-open", cx);
        for _ in 0..=place {
            bench.press("down", cx);
        }
        bench.press("enter", cx);
        assert_eq!(received.lock().unwrap()[place].0, app);
        assert!(!bench.shows("export-text", cx), "{app:?}");
    }
}

#[gpui_kit::test]
fn a_failed_sending_says_why_and_can_be_tried_again(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let photoshop = [DesignApp::Photoshop];
    install(
        &photoshop,
        || Err(anyhow::anyhow!("document verrouillé").into()),
        cx,
    );
    bench.click("export", cx);
    bench.click("export-open", cx);
    assert_eq!(
        bench.label("export-error", cx).unwrap(),
        "Photoshop n'a pas reçu les couleurs : document verrouillé"
    );
    install(&photoshop, || Err(Refusal::Forbidden), cx);
    bench.click("export-open", cx);
    let error = bench.label("export-error", cx).unwrap();
    assert!(error.contains("Automatisation"), "{error}");
    let received = install(&photoshop, || Ok(()), cx);
    bench.click("export-open", cx);
    assert_eq!(received.lock().unwrap().len(), 1);
    assert!(!bench.shows("export-text", cx));
}

#[gpui_kit::test]
fn without_adobe_nothing_is_offered(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    install(&[], || Ok(()), cx);
    bench.click("export", cx);
    assert!(bench.shows("export-save", cx));
    assert!(!bench.shows("export-open", cx));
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
    session.version = Some(changelog::current());
    cx.update_window(bench.window, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    assert_eq!(Session::load(&bench.session), session);
}

#[gpui_kit::test]
fn a_gradient_is_saved_then_reopened_with_its_settings(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    assert_eq!(bench.label("open-gradient", cx), None);
    bench.press("down", cx);
    bench.press("down", cx);
    bench.press("l", cx);
    let ocean = bench.codes(cx);

    // Sans nom, enregistrer en demande un ; Entrée suffit alors.
    bench.press(SAVE, cx);
    bench.press("enter", cx);
    assert!(
        bench.shows("entry-name", cx),
        "un nom vide ne va nulle part"
    );
    bench.act(cx, |window, cx| window.input("Océan", cx));
    bench.press("enter", cx);
    assert!(!bench.shows("entry-name", cx));
    assert_eq!(bench.label("toast", cx).unwrap(), "Enregistré : Océan");
    assert_eq!(bench.label("open-gradient", cx).unwrap(), "Océan");

    bench.press("x", cx);
    assert_eq!(bench.label("open-gradient", cx).unwrap(), "Océan (modifié)");
    bench.save_as("Nuit", cx);
    assert_eq!(bench.label("open-gradient", cx).unwrap(), "Nuit");
    assert_eq!(bench.names(), ["Nuit", "Océan"]);
    let night = bench.codes(cx);
    assert_ne!(night, ocean);

    bench.press(MY_COLORS, cx);
    bench.click_row("entry", 1, cx);
    assert_eq!(bench.codes(cx), ocean);
    assert_eq!(bench.label("open-gradient", cx).unwrap(), "Océan");
    let locked = bench.saved(cx).palette.ramp();
    assert_eq!(locked[1].kind, StepKind::Locked);

    // Ouvrir s'annule comme le reste, avec le nom qui va avec.
    bench.press(UNDO, cx);
    assert_eq!(bench.codes(cx), night);
    assert_eq!(bench.label("open-gradient", cx).unwrap(), "Nuit");
}

#[gpui_kit::test]
fn saving_again_updates_the_open_gradient_only(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.save_as("Un", cx);
    bench.save_as("Deux", cx);
    bench.press("x", cx);
    bench.click("save", cx);
    assert_eq!(bench.label("toast", cx).unwrap(), "Enregistré : Deux");
    assert_eq!(bench.label("open-gradient", cx).unwrap(), "Deux");

    // Revenir en arrière ne ramène pas vers « Un », ni vers un dégradé sans nom.
    bench.press(UNDO, cx);
    assert_eq!(bench.label("open-gradient", cx).unwrap(), "Deux (modifié)");
    bench.press(SAVE, cx);
    assert_eq!(bench.names(), ["Deux", "Un"]);

    // Le même nom dans la fenêtre met à jour ; un nom pris reçoit un numéro.
    bench.press("x", cx);
    bench.press(MY_COLORS, cx);
    bench.click("entry-save", cx);
    assert_eq!(bench.label("open-gradient", cx).unwrap(), "Deux");
    bench.save_as("Un", cx);
    assert_eq!(bench.names(), ["Un 2", "Deux", "Un"]);
}

#[gpui_kit::test]
fn the_list_is_tidied_and_every_change_undone(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.save_as("Un", cx);
    bench.press(MY_COLORS, cx);
    assert!(!bench.shows("undo-change", cx));

    bench.click_row("rename", 0, cx);
    bench.act(cx, |window, cx| window.input("Mer", cx));
    bench.press("escape", cx);
    assert!(
        bench.shows("library", cx),
        "Échap abandonne seulement le nom"
    );
    assert_eq!(bench.names(), ["Un"]);
    bench.click_row("rename", 0, cx);
    bench.act(cx, |window, cx| window.input("Mer", cx));
    bench.press("enter", cx);
    assert!(bench.shows("library", cx));
    assert_eq!(bench.names(), ["Mer"]);
    assert_eq!(bench.label("open-gradient", cx).unwrap(), "Mer");

    bench.click_row("duplicate", 0, cx);
    assert_eq!(bench.names(), ["Mer", "Mer 2"]);
    bench.click_row("delete", 0, cx);
    assert_eq!(bench.names(), ["Mer 2"]);
    assert_eq!(bench.label("open-gradient", cx), None);

    bench.click("undo-change", cx);
    assert_eq!(bench.names(), ["Mer", "Mer 2"]);
    assert_eq!(bench.label("open-gradient", cx).unwrap(), "Mer");
    bench.press(UNDO, cx);
    bench.press(UNDO, cx);
    assert_eq!(bench.names(), ["Un"]);
    assert!(!bench.shows("undo-change", cx));
    bench.press("escape", cx);
    assert!(!bench.shows("library", cx));
}

#[gpui_kit::test]
fn clicking_away_keeps_the_new_name(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    // Une fenêtre en arrière-plan ne signale pas les changements de champ.
    bench.act(cx, |window, _| window.activate_window());
    bench.save_as("Un", cx);
    bench.press(MY_COLORS, cx);
    bench.click_row("rename", 0, cx);
    bench.act(cx, |window, cx| window.input("Mer", cx));
    bench.retype("entry-name", "Nuit", cx);
    assert!(!bench.shows("new-name", cx));
    assert_eq!(bench.names(), ["Mer"]);
    bench.press("enter", cx);
    assert_eq!(bench.names(), ["Nuit", "Mer"]);
}

#[gpui_kit::test]
fn exports_use_the_open_gradient_s_name(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.save_as("Bleu océan", cx);
    bench.click("export", cx);
    bench.click("export-kind-Variables", cx);
    let shown = bench.label("export-text", cx).unwrap();
    assert!(shown.contains("  --bleu-ocean-1: #0EBEFF;"), "{shown}");
    bench.press("escape", cx);

    // Et l'application s'en souvient.
    let session = bench.saved(cx);
    let again = Bench {
        window: open(&bench.session, cx),
        session: bench.session.clone(),
        _folder: tempfile::tempdir().unwrap(),
    };
    assert!(session.gradient.is_some());
    assert_eq!(again.label("open-gradient", cx).unwrap(), "Bleu océan");
}

#[gpui_kit::test]
fn a_library_that_cannot_be_written_says_so(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.save_as("Un", cx);
    let path = bench.session.with_file_name("gradients.json");
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    bench.press("x", cx);
    bench.press(SAVE, cx);
    let toast = bench.label("toast", cx).unwrap();
    assert!(toast.starts_with("Enregistrement impossible : "), "{toast}");
    assert_eq!(bench.label("open-gradient", cx).unwrap(), "Un (modifié)");

    bench.press(MY_COLORS, cx);
    bench.click("entry-save", cx);
    assert!(
        bench.shows("library", cx),
        "la fenêtre reste avec le nom tapé"
    );
}

#[gpui_kit::test]
fn a_palette_gathers_colors_from_several_gradients(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let first = bench.codes(cx);
    assert!(
        !bench.shows("palette", cx),
        "vide, elle ne prend pas de place"
    );
    bench.click_band(0, cx);
    bench.press("a", cx);
    bench.keep(2, cx);
    assert_eq!(bench.swatches(cx), [&*first[0], &*first[2]]);

    // Elle reste là quand le dégradé change.
    bench.press("x", cx);
    bench.retype("from-text", "#123456", cx);
    bench.press("enter", cx);
    bench.keep(0, cx);
    let gathered = [&*first[0], &*first[2], "#123456"];
    assert_eq!(bench.swatches(cx), gathered);

    // Le même bouton retire la couleur, et tout s'annule.
    bench.keep(0, cx);
    assert_eq!(bench.swatches(cx), gathered[..2]);
    bench.press("escape", cx);
    bench.act(cx, |window, cx| window.click(("band", 1usize), cx));
    bench.press(UNDO, cx);
    assert_eq!(bench.swatches(cx), gathered);
    assert_eq!(bench.saved(cx).swatches.colors().len(), 3);

    bench.click("palette-close", cx);
    assert!(!bench.shows("palette", cx));
    bench.press(UNDO, cx);
    assert_eq!(bench.swatches(cx), gathered);
}

#[gpui_kit::test]
fn a_palette_color_is_named_moved_used_and_removed(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    // Une fenêtre en arrière-plan ne signale pas les changements de champ.
    bench.act(cx, |window, _| window.activate_window());
    let codes = bench.codes(cx);
    for index in 0..3 {
        bench.keep(index, cx);
    }
    bench.click_swatch(&codes[0], cx);
    bench.retype("palette-color-name", "fond", cx);
    bench.click("palette-right", cx);
    let named = format!("fond {}", codes[0]);
    assert_eq!(bench.swatches(cx), [&*codes[1], &*named, &*codes[2]]);

    // La bulle suit la couleur que l'on déplace.
    bench.click("palette-right", cx);
    assert_eq!(bench.swatches(cx), [&*codes[1], &*codes[2], &*named]);
    bench.click("palette-to", cx);
    assert!(!bench.shows("palette-color-name", cx));
    assert_eq!(bench.codes(cx).last(), Some(&codes[0]));

    bench.click_swatch(&codes[2], cx);
    bench.click("palette-from", cx);
    assert_eq!(bench.codes(cx)[0], codes[2]);

    bench.click_swatch(&codes[1], cx);
    bench.click("palette-remove", cx);
    assert_eq!(bench.swatches(cx), [&*codes[2], &*named]);
    // Un nom tapé lettre à lettre s'annule d'un coup.
    for _ in 0..5 {
        bench.press(UNDO, cx);
    }
    assert_eq!(bench.swatches(cx), [&*named, &*codes[1], &*codes[2]]);
    bench.press(UNDO, cx);
    assert_eq!(bench.swatches(cx), codes[..3]);
}

#[gpui_kit::test]
fn palettes_are_saved_beside_the_gradients(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.save_as("Océan", cx);
    bench.keep(0, cx);
    bench.click("palette-save", cx);
    bench.act(cx, |window, cx| window.input("Mon site", cx));
    bench.press("enter", cx);
    assert_eq!(bench.label("toast", cx).unwrap(), "Enregistré : Mon site");
    assert_eq!(bench.label("palette-name", cx).unwrap(), "Mon site");
    assert_eq!(bench.label("open-gradient", cx).unwrap(), "Océan");
    assert_eq!(bench.entries::<Swatches>(), ["Mon site"]);
    assert_eq!(bench.names(), ["Océan"]);

    bench.keep(1, cx);
    assert_eq!(
        bench.label("palette-name", cx).unwrap(),
        "Mon site (modifié)"
    );
    bench.click("palette-save", cx);
    assert_eq!(bench.label("palette-name", cx).unwrap(), "Mon site");
    bench.click("palette-close", cx);
    assert!(!bench.shows("palette", cx));

    // Elle se retrouve dans son onglet, sans toucher au dégradé.
    let gradient = bench.codes(cx);
    bench.press(MY_COLORS, cx);
    bench.click("library-tab-Palettes", cx);
    assert!(!bench.shows("entry-name", cx), "rien à enregistrer");
    bench.click_row("entry", 0, cx);
    assert_eq!(bench.swatches(cx), gradient[..2]);
    assert_eq!(bench.codes(cx), gradient);

    // Fermée, vidée ou supprimée, la barre ne reste pas pour rien.
    bench.press(MY_COLORS, cx);
    bench.click("library-tab-Palettes", cx);
    bench.click_row("delete", 0, cx);
    bench.press("escape", cx);
    assert_eq!(bench.label("palette-name", cx).as_deref(), Some("Palette"));
}

#[gpui_kit::test]
fn a_palette_exports_with_the_names_of_its_colors(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.keep(0, cx);
    bench.keep(1, cx);
    let codes = bench.codes(cx);
    bench.click_swatch(&codes[0], cx);
    bench.retype("palette-color-name", "Fond clair", cx);
    bench.press("enter", cx);
    bench.click("palette-export", cx);
    assert!(!bench.shows("export-kind-CSS", cx));
    assert_eq!(
        bench.label("export-text", cx).unwrap(),
        format!(
            ":root {{\n  --palette-fond-clair: {};\n  --palette-2: {};\n}}",
            codes[0], codes[1]
        )
    );
}

/// Ouvre une session écrite par `version`, comme le fait `main`.
fn news_after(
    version: Option<&str>,
    read: Option<&str>,
    cx: &mut TestAppContext,
) -> (Bench, Option<String>) {
    let parse = |version: &str| version.parse().unwrap();
    let session = Session {
        version: version.map(parse),
        news_read: read.map(parse),
        ..Session::default()
    };
    let bench = Bench::with_session(session, cx);
    bench.act(cx, |window, cx| {
        let root = window.root::<Root>().unwrap().unwrap();
        let view = root.read(cx).view().clone();
        let workspace = view.downcast::<Workspace>().unwrap();
        workspace.update(cx, |this, cx| this.show_news(window, cx));
    });
    let news = bench.label("news", cx);
    (bench, news)
}

#[gpui_kit::test]
fn a_new_version_shows_its_news_once(cx: &mut TestAppContext) {
    let current = changelog::current().to_string();
    // Une version d'avant ce suivi : seulement les nouveautés de celle-ci.
    let (bench, news) = news_after(None, None, cx);
    let news = news.unwrap();
    assert!(news.contains("### Ajouts") && !news.contains("## Version"));
    // Noté tout de suite, sans attendre la fermeture.
    let saved = Session::load(&bench.session);
    assert_eq!(saved.version, Some(changelog::current()));

    assert_eq!(news_after(Some(&current), None, cx).1, None);
    assert_eq!(news_after(Some("99.0.0"), None, cx).1, None);
}

#[gpui_kit::test]
fn skipped_versions_are_told_too_but_not_what_was_read(cx: &mut TestAppContext) {
    let current = changelog::current().to_string();
    let (_, news) = news_after(Some("1.1.0"), None, cx);
    let news = news.unwrap();
    for version in ["1.2.0", "1.3.0", &current] {
        assert!(news.contains(&format!("## Version {version}")), "{version}");
    }
    assert!(!news.contains("## Version 1.1.0"));

    let (_, news) = news_after(Some("1.1.0"), Some(&current), cx);
    assert!(!news.unwrap().contains(&format!("## Version {current}")));
}

#[gpui_kit::test]
fn about_leads_to_the_history(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    bench.click("about", cx);
    bench.click("about-news", cx);
    assert!(!bench.shows("about-news", cx));
    assert!(
        bench
            .label("news", cx)
            .unwrap()
            .contains("## Version 1.0.0")
    );
}

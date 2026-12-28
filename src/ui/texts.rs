//! Textes de l'interface, dans chaque langue.
//!
//! Une structure plutôt que des clés : un texte oublié ne compile pas.

use crate::{
    adobe,
    color::{Easing, Harmony, Mode},
    files::File,
};
use gpui_kit::{App, Global};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    French,
}

impl Language {
    /// La langue de l'ordinateur, ou l'anglais si on ne la parle pas.
    pub fn of_system() -> Self {
        Self::from_locale(&sys_locale::get_locale().unwrap_or_default())
    }

    /// Lit `fr`, `fr-FR`, `fr_CA.UTF-8`…
    fn from_locale(locale: &str) -> Self {
        let language = locale.split(['-', '_', '.', '@']).next();
        if language.is_some_and(|language| language.eq_ignore_ascii_case("fr")) {
            Language::French
        } else {
            Language::English
        }
    }

    pub(super) fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::French => "fr",
        }
    }
}

impl Global for Language {}

/// Les textes dans la langue choisie par `ui::init`.
pub fn texts(cx: &App) -> &'static Texts {
    match cx.global() {
        Language::English => &ENGLISH,
        Language::French => &FRENCH,
    }
}

pub struct Texts {
    decimal: char,
    rgb: &'static str,
    linear: &'static str,
    harmony_names: [&'static str; 4],

    pub about: &'static str,
    pub news: &'static str,
    pub news_of: fn(&str) -> String,
    pub developed_by: &'static str,
    pub copyright: &'static str,
    pub quit: &'static str,
    pub hide_panel: &'static str,
    pub show_panel: &'static str,
    pub undo: &'static str,
    pub redo: &'static str,
    pub support: &'static str,
    pub support_url: &'static str,

    pub from: &'static str,
    pub to: &'static str,
    pub first_color: &'static str,
    pub second_color: &'static str,
    pub step_color: &'static str,
    pub open_picker: &'static str,
    pub unknown_color: &'static str,
    pub random_color: &'static str,
    pub pick_on_screen: &'static str,
    pub picker_unavailable: &'static str,
    pub swap: &'static str,

    pub steps: &'static str,
    pub step_count: &'static str,
    pub interpolation: &'static str,
    pub easing: &'static str,
    pub code_format: &'static str,
    pub harmonies: &'static str,

    pub code_copied: fn(&str) -> String,
    /// Contrastes avec un texte blanc, puis noir.
    pub contrasts: fn(&str, &str) -> String,
    pub ramp: &'static str,
    pub edit_step: &'static str,
    pub lock: &'static str,
    pub unlock: &'static str,

    pub my_colors: &'static str,
    pub gradients: &'static str,
    pub palettes: &'static str,
    pub save: &'static str,
    pub save_gradient: &'static str,
    pub entry_name: &'static str,
    pub gradient_name_example: &'static str,
    pub palette_name_example: &'static str,
    pub no_gradients: &'static str,
    pub no_palettes: &'static str,
    pub no_colors: &'static str,
    /// Le nom de ce qui a changé depuis son enregistrement.
    pub modified: fn(&str) -> String,
    pub rename: &'static str,
    pub duplicate: &'static str,
    pub delete: &'static str,
    pub saved: fn(&str) -> String,
    pub renamed: fn(&str) -> String,
    pub duplicated: fn(&str) -> String,
    pub deleted: fn(&str) -> String,
    pub not_saved: fn(&str) -> String,

    pub palette: &'static str,
    pub add_to_palette: &'static str,
    pub remove_from_palette: &'static str,
    pub save_palette: &'static str,
    pub export_palette: &'static str,
    pub close_palette: &'static str,
    pub empty_palette: &'static str,
    pub color_name: &'static str,
    pub color_name_example: &'static str,
    pub use_in_gradient: &'static str,
    pub move_left: &'static str,
    pub move_right: &'static str,
    pub remove_color: &'static str,

    pub export: &'static str,
    pub export_title: &'static str,
    pub save_as: &'static str,
    pub image: &'static str,
    pub adobe_swatches: &'static str,
    pub figma_variables: &'static str,
    pub sketch_document: &'static str,
    pub file_saved: &'static str,
    pub file_not_saved: fn(&str) -> String,
    pub no_save_dialog: &'static str,
    pub open_in: &'static str,
    pub open_in_app: fn(adobe::App) -> String,
    pub opening: fn(adobe::App) -> String,
    pub opened: fn(adobe::App) -> String,
    pub not_opened: fn(adobe::App, &str) -> String,
    pub opening_forbidden: fn(adobe::App) -> String,
    pub copy: &'static str,
    pub export_copied: &'static str,

    pub update_to: fn(&str) -> String,
    pub new_version: fn(&str) -> String,
    pub downloading: fn(u8) -> String,
    pub restart_to_update: &'static str,
    pub installing: &'static str,
    pub update_failed: &'static str,
    pub download_version: fn(&str) -> String,
    pub download_url: &'static str,

    pub shortcuts: &'static str,
    pub change_band: &'static str,
    pub copy_code: &'static str,
    pub lock_step: &'static str,
    pub deselect: &'static str,
    pub show_help: &'static str,
    pub enter_key: &'static str,
    pub escape_key: &'static str,
}

impl Texts {
    pub fn mode(&self, mode: Mode) -> &'static str {
        match mode {
            Mode::Oklab => "OKLab",
            Mode::Oklch => "OKLCH",
            Mode::Hsl => "HSL",
            Mode::Rgb => self.rgb,
        }
    }

    pub fn easing(&self, easing: Easing) -> &'static str {
        match easing {
            Easing::Linear => self.linear,
            Easing::EaseIn => "Ease-in",
            Easing::EaseOut => "Ease-out",
            Easing::EaseInOut => "Ease-in-out",
        }
    }

    pub fn harmony(&self, harmony: Harmony) -> &'static str {
        self.harmony_names[harmony as usize]
    }

    pub fn file(&self, file: File) -> &'static str {
        match file {
            File::Image => self.image,
            File::Adobe => self.adobe_swatches,
            File::Figma => self.figma_variables,
            File::Sketch => self.sketch_document,
        }
    }

    /// Rapport arrondi vers le bas : 4,49 ne doit pas se lire 4,5.
    pub fn ratio(&self, ratio: f64) -> String {
        let tenths = (ratio * 10.).floor() as u32;
        format!("{}{}{}:1", tenths / 10, self.decimal, tenths % 10)
    }
}

static ENGLISH: Texts = Texts {
    decimal: '.',
    rgb: "RGB",
    linear: "Linear",
    harmony_names: ["Complementary", "Analogous", "Triadic", "Monochrome"],

    about: "About ColorSteps",
    news: "What's new",
    news_of: |version| format!("What's new in version {version}"),
    developed_by: "Developed by HabibSay",
    copyright: "© 2024–2026 HabibSay. Open source, under the MIT license.",
    quit: "Quit ColorSteps",
    hide_panel: "Hide settings",
    show_panel: "Show settings",
    undo: "Undo",
    redo: "Redo",
    support: "Support ColorSteps",
    support_url: concat!(env!("CARGO_PKG_REPOSITORY"), "#support-the-project"),

    from: "From",
    to: "To",
    first_color: "First color",
    second_color: "Second color",
    step_color: "Step color",
    open_picker: "Open the color picker",
    unknown_color: "Unknown color",
    random_color: "Random color",
    pick_on_screen: "Pick from the screen",
    picker_unavailable: "The eyedropper isn't available on this system.",
    swap: "Swap colors",

    steps: "Steps",
    step_count: "Number of steps",
    interpolation: "Interpolation",
    easing: "Easing",
    code_format: "Code format",
    harmonies: "Harmonies",

    code_copied: |code| format!("{code} copied"),
    contrasts: |white, black| format!("Contrast with white text: {white}, black: {black}"),
    ramp: "Gradient steps",
    edit_step: "Change this step",
    lock: "Lock",
    unlock: "Unlock",

    my_colors: "My colors",
    gradients: "Gradients",
    palettes: "Palettes",
    save: "Save",
    save_gradient: "Save the gradient",
    entry_name: "Name",
    gradient_name_example: "Name, for example Ocean",
    palette_name_example: "Name, for example My website",
    no_gradients: "Name this gradient to find it here later.",
    no_palettes: "Name this palette to find it here later.",
    no_colors: "The + on a band adds its color to a palette.",
    modified: |name| format!("{name} (modified)"),
    rename: "Rename",
    duplicate: "Duplicate",
    delete: "Delete",
    saved: |name| format!("Saved: {name}"),
    renamed: |name| format!("Renamed: {name}"),
    duplicated: |name| format!("Duplicated: {name}"),
    deleted: |name| format!("Deleted: {name}"),
    not_saved: |reason| format!("Not saved: {reason}."),

    palette: "Palette",
    add_to_palette: "Add to the palette",
    remove_from_palette: "Remove from the palette",
    save_palette: "Save the palette",
    export_palette: "Export the palette",
    close_palette: "Close the palette",
    empty_palette: "Empty the palette",
    color_name: "Color name",
    color_name_example: "Name, for example background",
    use_in_gradient: "Use in the gradient",
    move_left: "Move left",
    move_right: "Move right",
    remove_color: "Remove",

    export: "Export",
    export_title: "Export the gradient",
    save_as: "Save as",
    image: "Image",
    adobe_swatches: "Adobe swatches",
    figma_variables: "Figma variables",
    sketch_document: "Sketch document",
    file_saved: "File saved",
    file_not_saved: |reason| format!("File not saved: {reason}."),
    no_save_dialog: "the system couldn't open the save window",
    open_in: "Open in",
    open_in_app: |app| format!("Open in {}", app.name()),
    opening: |app| format!("Sending to {}…", app.name()),
    opened: |app| format!("Colors added in {}", app.name()),
    not_opened: |app, reason| format!("{} didn't get the colors: {reason}", app.name()),
    opening_forbidden: |app| {
        format!(
            "macOS stops ColorSteps from opening {}. Allow it in System Settings, under Privacy & Security, Automation.",
            app.name()
        )
    },
    copy: "Copy",
    export_copied: "Code copied",

    update_to: |version| format!("Update to {version}"),
    new_version: |version| {
        format!(
            "ColorSteps {version} is out, you have {}",
            env!("CARGO_PKG_VERSION")
        )
    },
    downloading: |percent| format!("Downloading {percent}%"),
    restart_to_update: "Restart to update",
    installing: "Installing…",
    update_failed: "The update didn't go through. You can download it from the website.",
    download_version: |version| format!("Download {version}"),
    download_url: "https://colorsteps.pages.dev/#download",

    shortcuts: "Keyboard shortcuts",
    change_band: "Change band",
    copy_code: "Copy the code",
    lock_step: "Lock the step",
    deselect: "Deselect or close",
    show_help: "Show this help",
    enter_key: "Enter",
    escape_key: "Esc",
};

static FRENCH: Texts = Texts {
    decimal: ',',
    rgb: "RVB",
    linear: "Linéaire",
    harmony_names: ["Complémentaire", "Analogue", "Triadique", "Monochrome"],

    about: "À propos de ColorSteps",
    news: "Nouveautés",
    news_of: |version| format!("Nouveautés de la version {version}"),
    developed_by: "Développé par HabibSay",
    copyright: "© 2024–2026 HabibSay. Libre et gratuit, sous licence MIT.",
    quit: "Quitter ColorSteps",
    hide_panel: "Masquer les réglages",
    show_panel: "Afficher les réglages",
    undo: "Annuler",
    redo: "Rétablir",
    support: "Soutenir ColorSteps",
    support_url: concat!(
        env!("CARGO_PKG_REPOSITORY"),
        "/blob/main/README.fr.md#soutenir-le-projet"
    ),

    from: "De",
    to: "Vers",
    first_color: "Première couleur",
    second_color: "Deuxième couleur",
    step_color: "Couleur de l'étape",
    open_picker: "Ouvrir le nuancier",
    unknown_color: "Couleur non reconnue",
    random_color: "Couleur au hasard",
    pick_on_screen: "Prélever à l'écran",
    picker_unavailable: "La pipette n'est pas disponible sur ce système.",
    swap: "Inverser les couleurs",

    steps: "Étapes",
    step_count: "Nombre d'étapes",
    interpolation: "Interpolation",
    easing: "Progression",
    code_format: "Format des codes",
    harmonies: "Harmonies",

    code_copied: |code| format!("{code} copié"),
    contrasts: |white, black| format!("Contraste avec un texte blanc : {white}, noir : {black}"),
    ramp: "Étapes du dégradé",
    edit_step: "Modifier cette étape",
    lock: "Verrouiller",
    unlock: "Déverrouiller",

    my_colors: "Mes couleurs",
    gradients: "Dégradés",
    palettes: "Palettes",
    save: "Enregistrer",
    save_gradient: "Enregistrer le dégradé",
    entry_name: "Nom",
    gradient_name_example: "Nom, par exemple Océan",
    palette_name_example: "Nom, par exemple Mon site",
    no_gradients: "Donnez un nom à ce dégradé pour le retrouver ici.",
    no_palettes: "Donnez un nom à cette palette pour la retrouver ici.",
    no_colors: "Le + d'une bande ajoute sa couleur à une palette.",
    modified: |name| format!("{name} (modifié)"),
    rename: "Renommer",
    duplicate: "Dupliquer",
    delete: "Supprimer",
    saved: |name| format!("Enregistré : {name}"),
    renamed: |name| format!("Renommé : {name}"),
    duplicated: |name| format!("Dupliqué : {name}"),
    deleted: |name| format!("Supprimé : {name}"),
    not_saved: |reason| format!("Enregistrement impossible : {reason}."),

    palette: "Palette",
    add_to_palette: "Ajouter à la palette",
    remove_from_palette: "Retirer de la palette",
    save_palette: "Enregistrer la palette",
    export_palette: "Exporter la palette",
    close_palette: "Fermer la palette",
    empty_palette: "Vider la palette",
    color_name: "Nom de la couleur",
    color_name_example: "Nom, par exemple fond",
    use_in_gradient: "Utiliser dans le dégradé",
    move_left: "Déplacer à gauche",
    move_right: "Déplacer à droite",
    remove_color: "Retirer",

    export: "Exporter",
    export_title: "Exporter le dégradé",
    save_as: "Enregistrer sous",
    image: "Image",
    adobe_swatches: "Nuancier Adobe",
    figma_variables: "Variables Figma",
    sketch_document: "Document Sketch",
    file_saved: "Fichier enregistré",
    file_not_saved: |reason| format!("Fichier non enregistré : {reason}."),
    no_save_dialog: "le système n'a pas pu ouvrir la fenêtre d'enregistrement",
    open_in: "Ouvrir dans",
    open_in_app: |app| format!("Ouvrir dans {}", app.name()),
    opening: |app| format!("Envoi à {}…", app.name()),
    opened: |app| format!("Couleurs ajoutées dans {}", app.name()),
    not_opened: |app, reason| format!("{} n'a pas reçu les couleurs : {reason}", app.name()),
    opening_forbidden: |app| {
        format!(
            "macOS empêche ColorSteps d'ouvrir {}. Autorisez-le dans Réglages Système, Confidentialité et sécurité, Automatisation.",
            app.name()
        )
    },
    copy: "Copier",
    export_copied: "Code copié",

    update_to: |version| format!("Passer à la version {version}"),
    new_version: |version| {
        format!(
            "ColorSteps {version} est sortie, vous avez la {}",
            env!("CARGO_PKG_VERSION")
        )
    },
    downloading: |percent| format!("Téléchargement {percent} %"),
    restart_to_update: "Redémarrer pour mettre à jour",
    installing: "Installation…",
    update_failed: "La mise à jour n'a pas abouti. Vous pouvez la télécharger sur le site.",
    download_version: |version| format!("Télécharger la {version}"),
    download_url: "https://colorsteps.pages.dev/fr/#download",

    shortcuts: "Raccourcis clavier",
    change_band: "Changer de bande",
    copy_code: "Copier le code",
    lock_step: "Verrouiller l'étape",
    deselect: "Désélectionner ou fermer",
    show_help: "Afficher cette aide",
    enter_key: "Entrée",
    escape_key: "Échap",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn french_computers_get_french_and_the_others_english() {
        for locale in ["fr", "fr-FR", "fr_CA.UTF-8", "FR", "fr@euro"] {
            assert_eq!(Language::from_locale(locale), Language::French, "{locale}");
        }
        for locale in ["", "C", "en-US", "de_DE.UTF-8", "fy-NL", "fro", "frr_DE"] {
            assert_eq!(Language::from_locale(locale), Language::English, "{locale}");
        }
    }

    #[test]
    fn ratios_never_round_up_to_a_grade() {
        assert_eq!(FRENCH.ratio(4.499), "4,4:1");
        assert_eq!(ENGLISH.ratio(21.), "21.0:1");
    }

    #[test]
    fn harmonies_have_their_own_name() {
        for (index, harmony) in Harmony::ALL.into_iter().enumerate() {
            assert_eq!(harmony as usize, index);
        }
        assert_eq!(ENGLISH.harmony(Harmony::Triadic), "Triadic");
    }
}

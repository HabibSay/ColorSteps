//! Textes de l'interface, dans chaque langue.
//!
//! Une structure plutôt que des clés : un texte oublié ne compile pas.

use crate::{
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

    pub my_gradients: &'static str,
    pub save: &'static str,
    pub save_gradient: &'static str,
    pub gradient_name: &'static str,
    pub name_example: &'static str,
    pub no_gradients: &'static str,
    /// Le nom d'un dégradé modifié depuis son enregistrement.
    pub modified: fn(&str) -> String,
    pub rename: &'static str,
    pub duplicate: &'static str,
    pub delete: &'static str,
    pub gradient_saved: fn(&str) -> String,
    pub gradient_renamed: fn(&str) -> String,
    pub gradient_duplicated: fn(&str) -> String,
    pub gradient_deleted: fn(&str) -> String,
    pub gradients_not_saved: fn(&str) -> String,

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
    pub copy: &'static str,
    pub copied: &'static str,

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

    my_gradients: "My gradients",
    save: "Save",
    save_gradient: "Save the gradient",
    gradient_name: "Gradient name",
    name_example: "Name, for example Ocean",
    no_gradients: "Name this gradient to find it here later.",
    modified: |name| format!("{name} (modified)"),
    rename: "Rename",
    duplicate: "Duplicate",
    delete: "Delete",
    gradient_saved: |name| format!("“{name}” saved"),
    gradient_renamed: |name| format!("“{name}” renamed"),
    gradient_duplicated: |name| format!("“{name}” duplicated"),
    gradient_deleted: |name| format!("“{name}” deleted"),
    gradients_not_saved: |reason| format!("Gradients not saved: {reason}."),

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
    copy: "Copy",
    copied: "Copied",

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
    download_url: "https://habibsay.github.io/ColorSteps/#download",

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

    my_gradients: "Mes dégradés",
    save: "Enregistrer",
    save_gradient: "Enregistrer le dégradé",
    gradient_name: "Nom du dégradé",
    name_example: "Nom, par exemple Océan",
    no_gradients: "Donnez un nom à ce dégradé pour le retrouver ici.",
    modified: |name| format!("{name} (modifié)"),
    rename: "Renommer",
    duplicate: "Dupliquer",
    delete: "Supprimer",
    gradient_saved: |name| format!("« {name} » enregistré"),
    gradient_renamed: |name| format!("« {name} » renommé"),
    gradient_duplicated: |name| format!("« {name} » dupliqué"),
    gradient_deleted: |name| format!("« {name} » supprimé"),
    gradients_not_saved: |reason| format!("Dégradés non enregistrés : {reason}."),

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
    copy: "Copier",
    copied: "Copié",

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
    download_url: "https://habibsay.github.io/ColorSteps/fr/#download",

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

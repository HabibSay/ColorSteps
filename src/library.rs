//! « Mes couleurs » : les dégradés et les palettes enregistrés sous un nom.
//!
//! Chaque changement relit le fichier avant de le réécrire : deux fenêtres de
//! l'application ne s'effacent donc rien.

use crate::{palette::Palette, session, swatches::Swatches};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const NAME_LENGTH: usize = 60;

/// Reste le même quand le nom change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Id(u64);

/// Ce que l'on enregistre sous un nom.
pub trait Content: Clone + Serialize + DeserializeOwned {
    /// Nom du fichier et de la liste qu'il contient.
    const LIST: &'static str;

    /// Ramène un contenu lu sur le disque dans les limites de l'application.
    fn sanitize(&mut self);
}

impl Content for Palette {
    const LIST: &'static str = "gradients";

    fn sanitize(&mut self) {
        self.sanitize();
    }
}

impl Content for Swatches {
    const LIST: &'static str = "palettes";

    fn sanitize(&mut self) {
        self.sanitize();
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry<T> {
    pub id: Id,
    pub name: String,
    pub content: T,
}

/// Un changement que l'on peut annuler, avec le nom d'avant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change<T> {
    Renamed { id: Id, name: String },
    Duplicated { copy: Id, name: String },
    Deleted { place: usize, entry: Entry<T> },
}

#[derive(Debug, Default)]
pub struct Library<T> {
    path: Option<PathBuf>,
    entries: Vec<Entry<T>>,
    changes: Vec<Change<T>>,
}

impl<T: Content> Library<T> {
    /// Ouvre la liste rangée dans `folder`. Sans dossier, rien n'est lu ni écrit.
    pub fn load(folder: Option<&Path>) -> Self {
        let path = folder.map(|folder| folder.join(T::LIST).with_extension("json"));
        let entries = path.as_deref().map(read).transpose();
        let entries = entries.unwrap_or_else(|error| {
            eprintln!("{} illisible : {error}", T::LIST);
            None
        });
        Self {
            path,
            entries: entries.unwrap_or_default().0,
            changes: Vec::new(),
        }
    }

    /// Reprend ce qu'une autre fenêtre a pu enregistrer.
    pub fn reload(&mut self) {
        if let Some(Ok((entries, _))) = self.path.as_deref().map(read) {
            self.entries = entries;
        }
    }

    /// Du plus récent au plus ancien.
    pub fn entries(&self) -> &[Entry<T>] {
        &self.entries
    }

    pub fn get(&self, id: Id) -> Option<&Entry<T>> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// Ce que `undo` annulera.
    pub fn last_change(&self) -> Option<&Change<T>> {
        self.changes.last()
    }

    /// Enregistre une nouvelle entrée, avec un numéro si le nom est déjà pris.
    /// Rien si le nom est vide.
    pub fn add(&mut self, name: &str, content: &T) -> io::Result<Option<Id>> {
        let name = clean(name);
        if name.is_empty() {
            return Ok(None);
        }
        self.write(|entries| {
            let id = new_id(entries);
            let entry = Entry {
                id,
                name: free_name(entries, name, None),
                content: content.clone(),
            };
            entries.insert(0, entry);
            Some(id)
        })
    }

    /// Remplace le contenu d'une entrée. Faux si elle n'existe plus.
    pub fn update(&mut self, id: Id, content: &T) -> io::Result<bool> {
        let found = self.write(|entries| {
            let found = entries.iter_mut().find(|entry| entry.id == id);
            found.map(|entry| entry.content = content.clone()).is_some()
        })?;
        // Annuler la copie effacerait ce qu'on vient d'y enregistrer.
        self.changes
            .retain(|change| !matches!(change, Change::Duplicated { copy, .. } if *copy == id));
        Ok(found)
    }

    /// Change le nom, avec un numéro si une autre entrée le porte.
    pub fn rename(&mut self, id: Id, name: &str) -> io::Result<()> {
        let name = clean(name);
        if name.is_empty() || self.get(id).is_some_and(|entry| entry.name == name) {
            return Ok(());
        }
        self.change(|entries| {
            let place = place(entries, id)?;
            let name = free_name(entries, name, Some(id));
            let name = std::mem::replace(&mut entries[place].name, name);
            Some(Change::Renamed { id, name })
        })
    }

    pub fn duplicate(&mut self, id: Id) -> io::Result<()> {
        self.change(|entries| {
            let place = place(entries, id)?;
            let Entry { name, content, .. } = entries[place].clone();
            let copy = new_id(entries);
            let entry = Entry {
                id: copy,
                name: free_name(entries, name.clone(), None),
                content,
            };
            entries.insert(place + 1, entry);
            Some(Change::Duplicated { copy, name })
        })
    }

    pub fn delete(&mut self, id: Id) -> io::Result<()> {
        self.change(|entries| {
            let place = place(entries, id)?;
            let entry = entries.remove(place);
            Some(Change::Deleted { place, entry })
        })
    }

    /// Annule le dernier renommage, la dernière copie ou suppression.
    pub fn undo(&mut self) -> io::Result<()> {
        let Some(change) = self.changes.last().cloned() else {
            return Ok(());
        };
        self.write(|entries| match change {
            Change::Renamed { id, name } => {
                // L'ancien nom a pu être repris entre-temps.
                let name = free_name(entries, name, Some(id));
                if let Some(place) = place(entries, id) {
                    entries[place].name = name;
                }
            }
            Change::Duplicated { copy, .. } => entries.retain(|entry| entry.id != copy),
            Change::Deleted { place, mut entry } => {
                entry.name = free_name(entries, entry.name, None);
                entries.insert(place.min(entries.len()), entry);
            }
        })?;
        self.changes.pop();
        Ok(())
    }

    fn change(
        &mut self,
        change: impl FnOnce(&mut Vec<Entry<T>>) -> Option<Change<T>>,
    ) -> io::Result<()> {
        let change = self.write(change)?;
        self.changes.extend(change);
        Ok(())
    }

    /// En cas d'échec, rien ne change, ni ici ni sur le disque.
    fn write<R>(&mut self, change: impl FnOnce(&mut Vec<Entry<T>>) -> R) -> io::Result<R> {
        let Some(path) = &self.path else {
            return Ok(change(&mut self.entries));
        };
        let (mut entries, damaged) = read(path)?;
        if damaged {
            let now = SystemTime::now().duration_since(UNIX_EPOCH);
            let copy = format!("{}-{}.json", T::LIST, now.unwrap_or_default().as_secs());
            fs::copy(path, path.with_file_name(copy))?;
        }
        let result = change(&mut entries);
        session::write(path, &serde_json::json!({ T::LIST: entries }))?;
        self.entries = entries;
        Ok(result)
    }
}

/// Les entrées lisibles, et s'il a fallu en laisser.
fn read<T: Content>(path: &Path) -> io::Result<(Vec<Entry<T>>, bool)> {
    let bytes = match fs::read(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Default::default()),
        bytes => bytes?,
    };
    let file: Value = serde_json::from_slice(&bytes).unwrap_or_default();
    let Some(list) = file[T::LIST].as_array() else {
        return Ok((Vec::new(), true));
    };
    let entries: Vec<_> = list
        .iter()
        .filter_map(|entry| Entry::<T>::deserialize(entry).ok())
        .map(|mut entry| {
            entry.content.sanitize();
            entry
        })
        .collect();
    let damaged = entries.len() < list.len();
    Ok((entries, damaged))
}

fn place<T>(entries: &[Entry<T>], id: Id) -> Option<usize> {
    entries.iter().position(|entry| entry.id == id)
}

fn new_id<T>(entries: &[Entry<T>]) -> Id {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let mut id = Id(now.unwrap_or_default().as_nanos() as u64);
    while place(entries, id).is_some() {
        id.0 += 1;
    }
    id
}

/// Une seule ligne, sans espaces en trop.
pub fn clean(name: &str) -> String {
    let words: Vec<_> = name.split_whitespace().collect();
    let short: String = words.join(" ").chars().take(NAME_LENGTH).collect();
    short.trim_end().to_owned()
}

/// Le nom s'il est libre, sinon « nom 2 », « nom 3 »… `own` est l'entrée que
/// l'on renomme : son propre nom ne la gêne pas.
fn free_name<T>(entries: &[Entry<T>], name: String, own: Option<Id>) -> String {
    let taken = |name: &str| {
        entries
            .iter()
            .any(|entry| entry.name == name && Some(entry.id) != own)
    };
    if !taken(&name) {
        return name;
    }
    // « Océan 2 » donne « Océan 3 », et non « Océan 2 2 ».
    let base = match name.rsplit_once(' ') {
        Some((base, number)) if number.parse::<u32>().is_ok() => base,
        _ => &name,
    };
    (2u32..)
        .map(|number| format!("{base} {number}"))
        .find(|name| !taken(name))
        .unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Rgb;

    fn gray(steps: usize) -> Palette {
        let mut palette = Palette::new(Rgb::BLACK, Rgb::WHITE);
        palette.set_steps(steps);
        palette
    }

    fn names(library: &Library<Palette>) -> Vec<&str> {
        let entries = library.entries().iter();
        entries.map(|entry| entry.name.as_str()).collect()
    }

    fn add(library: &mut Library<Palette>, name: &str) -> Id {
        library.add(name, &gray(5)).unwrap().unwrap()
    }

    /// Une bibliothèque sur le disque, et son dossier à garder jusqu'au bout.
    fn on_disk() -> (Library<Palette>, PathBuf, tempfile::TempDir) {
        let folder = tempfile::tempdir().unwrap();
        let nested = folder.path().join("nested");
        let library = Library::load(Some(&nested));
        (library, nested.join("gradients.json"), folder)
    }

    #[test]
    fn gradients_come_back_with_their_locks() {
        let (mut library, path, _folder) = on_disk();
        assert!(library.entries().is_empty());
        let mut palette = gray(9);
        palette.set_step_color(4, Rgb::new(255, 0, 0));
        library.add("  Océan \n du soir ", &palette).unwrap();
        add(&mut library, "Second");
        assert_eq!(library.add(" \n", &palette).unwrap(), None);

        let again = Library::<Palette>::load(path.parent());
        assert_eq!(names(&again), ["Second", "Océan du soir"]);
        assert_eq!(again.entries()[1].content, palette);
        assert_eq!(again.entries(), library.entries());
    }

    #[test]
    fn updating_changes_only_the_colors() {
        let mut library = Library::<Palette>::default();
        let id = add(&mut library, "Océan");
        add(&mut library, "Autre");
        assert!(library.update(id, &gray(7)).unwrap());
        assert_eq!(names(&library), ["Autre", "Océan"]);
        assert_eq!(library.get(id).unwrap().content, gray(7));
        library.delete(id).unwrap();
        assert!(!library.update(id, &gray(3)).unwrap());
    }

    #[test]
    fn names_stay_unique() {
        let mut library = Library::<Palette>::default();
        let id = add(&mut library, "Océan");
        library.duplicate(id).unwrap();
        library.duplicate(library.entries()[1].id).unwrap();
        assert_eq!(names(&library), ["Océan", "Océan 2", "Océan 3"]);
        let last = library.entries()[2].id;
        library.rename(last, "Océan").unwrap();
        assert_eq!(library.get(last).unwrap().name, "Océan 3");
        add(&mut library, "Océan");
        assert_eq!(names(&library)[0], "Océan 4");
    }

    #[test]
    fn every_change_can_be_undone() {
        let mut library = Library::<Palette>::default();
        let id = add(&mut library, "C");
        add(&mut library, "B");
        library.rename(id, " C ").unwrap();
        library.rename(id, "").unwrap();
        assert_eq!(library.last_change(), None, "rien n'a changé");

        let mut before = vec![library.entries().to_vec()];
        library.duplicate(id).unwrap();
        before.push(library.entries().to_vec());
        library.rename(id, "Z").unwrap();
        before.push(library.entries().to_vec());
        library.delete(id).unwrap();
        while let Some(expected) = before.pop() {
            assert_ne!(library.entries(), expected);
            library.undo().unwrap();
            assert_eq!(library.entries(), expected);
        }
        library.undo().unwrap();
        assert_eq!(names(&library), ["B", "C"]);
    }

    #[test]
    fn undoing_never_loses_a_later_save() {
        let mut library = Library::<Palette>::default();
        let id = add(&mut library, "Océan");
        library.rename(id, "Mer").unwrap();
        library.duplicate(id).unwrap();
        let copy = library.entries()[1].id;
        library.update(id, &gray(7)).unwrap();
        library.update(copy, &gray(9)).unwrap();
        library.undo().unwrap();
        assert_eq!(names(&library), ["Océan", "Mer 2"]);
        assert_eq!(library.get(id).unwrap().content, gray(7));
        assert_eq!(library.get(copy).unwrap().content, gray(9));

        // Le nom d'un dégradé supprimé a été repris.
        library.delete(id).unwrap();
        add(&mut library, "Océan");
        library.undo().unwrap();
        assert_eq!(names(&library), ["Océan 2", "Océan", "Mer 2"]);
    }

    #[test]
    fn two_windows_keep_each_other_s_gradients() {
        let (mut one, path, _folder) = on_disk();
        let mut two = Library::<Palette>::load(path.parent());
        let first = add(&mut one, "Première");
        add(&mut two, "Seconde");
        assert_eq!(names(&two), ["Seconde", "Première"]);
        two.delete(first).unwrap();
        assert_eq!(names(&one), ["Première"]);
        one.reload();
        assert_eq!(names(&one), ["Seconde"]);
        one.delete(first).unwrap();
        assert_eq!(one.last_change(), None);
    }

    #[test]
    fn a_damaged_file_is_set_aside_before_being_written() {
        let good = r##"{"id": 1, "name": "Bon", "content": {"from": "#FF0000", "steps": 900}}"##;
        for (text, kept) in [
            ("{".to_owned(), vec![]),
            ("[]".to_owned(), vec![]),
            (
                format!(r#"{{"gradients": [{good}, {{"id": 2}}]}}"#),
                vec!["Bon"],
            ),
        ] {
            let (_, path, _folder) = on_disk();
            let parent = path.parent().unwrap();
            let files = || {
                let files = fs::read_dir(parent).unwrap();
                files.map(|file| file.unwrap().path()).collect::<Vec<_>>()
            };
            fs::create_dir_all(parent).unwrap();
            fs::write(&path, &text).unwrap();
            let mut library = Library::load(path.parent());
            assert_eq!(names(&library), kept);
            assert_eq!(files().len(), 1, "lire ne change rien");

            add(&mut library, "Nouveau");
            add(&mut library, "Encore");
            assert_eq!(files().len(), 2);
            let copy = files().into_iter().find(|file| *file != path).unwrap();
            assert_eq!(fs::read_to_string(copy).unwrap(), text);
        }
    }

    #[test]
    fn a_failed_write_changes_nothing() {
        let (mut library, path, _folder) = on_disk();
        let id = add(&mut library, "Océan");
        library.rename(id, "Mer").unwrap();
        // Un dossier à la place du fichier : ni lecture ni écriture.
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(library.delete(id).is_err());
        assert!(library.undo().is_err());
        assert!(library.add("Autre", &gray(5)).is_err());
        assert_eq!(names(&library), ["Mer"]);
        assert!(library.last_change().is_some());
    }

    #[test]
    fn palettes_have_their_own_file() {
        let folder = tempfile::tempdir().unwrap();
        let mut swatches = Swatches::default();
        swatches.toggle(Rgb::BLACK);
        swatches.rename(Rgb::BLACK, "texte");
        let mut library = Library::load(Some(folder.path()));
        library.add("Mon site", &swatches).unwrap();
        assert!(
            Library::<Palette>::load(Some(folder.path()))
                .entries()
                .is_empty()
        );
        let again = Library::<Swatches>::load(Some(folder.path()));
        assert_eq!(again.entries()[0].content, swatches);
        let text = fs::read_to_string(folder.path().join("palettes.json")).unwrap();
        assert!(text.contains(r##""color": "#000000""##), "{text}");
    }

    #[test]
    fn long_names_are_cut() {
        assert_eq!(clean(&"é".repeat(90)), "é".repeat(60));
        assert_eq!(clean(&format!("{} b", "a".repeat(59))), "a".repeat(59));
    }
}

//! Annuler et rétablir, par copies successives de l'état.

use std::time::{Duration, Instant};

const LIMIT: usize = 200;
const MERGE_WINDOW: Duration = Duration::from_millis(800);

/// Historique d'états `T`. Les modifications rapprochées de même clé `K`
/// (un curseur que l'on fait glisser) comptent pour une seule.
#[derive(Debug)]
pub struct History<T, K> {
    past: Vec<T>,
    future: Vec<T>,
    last: Option<(K, Instant)>,
}

impl<T, K> Default for History<T, K> {
    fn default() -> Self {
        Self {
            past: Vec::new(),
            future: Vec::new(),
            last: None,
        }
    }
}

impl<T, K: PartialEq> History<T, K> {
    /// Note l'état d'avant une modification. Sans clé, elle ne fusionne pas.
    pub fn record(&mut self, before: T, key: Option<K>, now: Instant) {
        let merges = match (&key, &self.last) {
            (Some(key), Some((last, at))) => key == last && now.duration_since(*at) <= MERGE_WINDOW,
            _ => false,
        };
        self.future.clear();
        self.last = key.map(|key| (key, now));
        if !merges {
            self.past.push(before);
            if self.past.len() > LIMIT {
                self.past.remove(0);
            }
        }
    }

    /// Rend l'état précédent, en gardant `current` pour rétablir.
    pub fn undo(&mut self, current: T) -> Option<T> {
        let previous = self.past.pop()?;
        self.future.push(current);
        self.last = None;
        Some(previous)
    }

    pub fn redo(&mut self, current: T) -> Option<T> {
        let next = self.future.pop()?;
        self.past.push(current);
        self.last = None;
        Some(next)
    }

    /// Modifie, de part et d'autre de l'état actuel, les états voisins qui
    /// répondent à `same`.
    pub fn change_neighbors(&mut self, same: impl Fn(&T) -> bool, change: impl Fn(&mut T)) {
        for states in [&mut self.past, &mut self.future] {
            let neighbors = states.iter_mut().rev().take_while(|state| same(state));
            neighbors.for_each(&change);
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_and_redo_walk_the_same_path() {
        let mut history = History::<_, ()>::default();
        let now = Instant::now();
        history.record(1, None, now);
        history.record(2, None, now);
        assert_eq!(history.undo(3), Some(2));
        assert_eq!(history.undo(2), Some(1));
        assert_eq!(history.undo(1), None);
        assert_eq!(history.redo(1), Some(2));
        assert_eq!(history.redo(2), Some(3));
        assert_eq!(history.redo(3), None);
        assert!(history.can_undo() && !history.can_redo());
    }

    #[test]
    fn close_edits_with_the_same_key_merge() {
        let mut history = History::default();
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        history.record(1, Some("steps"), at(0));
        history.record(2, Some("steps"), at(500));
        history.record(3, Some("steps"), at(1000));
        assert_eq!(history.undo(4), Some(1));

        history.record(1, Some("steps"), at(1100));
        history.record(2, Some("from"), at(1200));
        history.record(3, Some("from"), at(9000));
        history.record(4, None, at(9001));
        history.record(5, None, at(9002));
        assert_eq!(
            [5, 4, 3, 2, 1].map(|state| history.undo(state + 1)),
            [5, 4, 3, 2, 1].map(Some)
        );
    }

    #[test]
    fn a_new_edit_clears_redo_even_when_it_merges() {
        let mut history = History::default();
        let now = Instant::now();
        history.record(1, Some("a"), now);
        history.undo(2);
        assert!(history.can_redo());
        history.record(1, Some("a"), now);
        assert!(!history.can_redo());
        assert_eq!(history.undo(3), Some(1));
    }

    #[test]
    fn only_neighbors_change() {
        let mut history = History::<_, ()>::default();
        for state in [1, 9, 2, 3, 4, 9, 5] {
            history.record(state, None, Instant::now());
        }
        for current in [6, 5, 9] {
            history.undo(current);
        }
        // Passé : 1 9 2 3 — présent : 4 — futur : 9 5 6.
        history.change_neighbors(|state| *state < 9, |state| *state += 10);
        assert_eq!(history.past, [1, 9, 12, 13]);
        assert_eq!(history.future, [6, 5, 9]);
    }

    #[test]
    fn old_states_are_dropped() {
        let mut history = History::<_, ()>::default();
        for state in 0..LIMIT + 5 {
            history.record(state, None, Instant::now());
        }
        assert_eq!(history.past.len(), LIMIT);
        assert_eq!(history.past[0], 5);
    }
}

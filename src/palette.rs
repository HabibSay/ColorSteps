//! La palette : deux couleurs, un nombre d'étapes et des étapes verrouillées.

use crate::color::{Easing, Mode, Rgb, mix};
use serde::{Deserialize, Serialize};

pub const MIN_STEPS: usize = 3;
pub const MAX_STEPS: usize = 17;

/// Une étape verrouillée, par laquelle le dégradé doit passer.
///
/// Sa place est la fraction exacte `index / of` du dégradé et non un numéro
/// d'étape : elle garde donc sa position quand le nombre d'étapes change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anchor {
    pub index: usize,
    pub of: usize,
    pub color: Rgb,
}

impl Anchor {
    /// Étape la plus proche parmi `steps`, sans jamais recouvrir une extrémité.
    fn slot(&self, steps: usize) -> usize {
        let last = steps - 1;
        ((2 * self.index * last + self.of) / (2 * self.of)).clamp(1, last - 1)
    }

    /// Distance à cette étape, en fractions d'étape.
    fn distance(&self, steps: usize) -> f64 {
        let exact = (self.index * (steps - 1)) as f64 / self.of as f64;
        (exact - self.slot(steps) as f64).abs()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepKind {
    /// Première ou dernière étape : l'une des deux couleurs choisies.
    End,
    Locked,
    Free,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub color: Rgb,
    pub kind: StepKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Palette {
    pub from: Rgb,
    pub to: Rgb,
    steps: usize,
    pub mode: Mode,
    pub easing: Easing,
    anchors: Vec<Anchor>,
}

impl Default for Palette {
    fn default() -> Self {
        Self::new(Rgb::from_u32(0x0EBEFF), Rgb::from_u32(0xFF42B3))
    }
}

impl Palette {
    /// Dix étapes OKLab régulières entre deux couleurs.
    pub fn new(from: Rgb, to: Rgb) -> Self {
        Self {
            from,
            to,
            steps: 10,
            mode: Mode::default(),
            easing: Easing::default(),
            anchors: Vec::new(),
        }
    }

    pub fn steps(&self) -> usize {
        self.steps
    }

    pub fn set_steps(&mut self, steps: usize) {
        self.steps = steps.clamp(MIN_STEPS, MAX_STEPS);
    }

    /// Les étapes du dégradé, de `from` à `to`.
    pub fn ramp(&self) -> Vec<Step> {
        let last = self.steps - 1;
        let mut ramp = vec![
            Step {
                color: self.from,
                kind: StepKind::End,
            };
            self.steps
        ];
        ramp[last].color = self.to;

        // Chaque segment entre deux étapes fixes est interpolé séparément. La
        // courbe reste celle du dégradé entier, ramenée au segment.
        let ease = |index: usize| self.easing.at(index as f64 / last as f64);
        let mut start = 0;
        for end in 1..=last {
            if end < last {
                let Some(anchor) = self.anchor_at(end) else {
                    continue;
                };
                ramp[end] = Step {
                    color: anchor.color,
                    kind: StepKind::Locked,
                };
            }
            let (from, to) = (ramp[start].color, ramp[end].color);
            for (index, step) in ramp.iter_mut().enumerate().take(end).skip(start + 1) {
                let t = (ease(index) - ease(start)) / (ease(end) - ease(start));
                *step = Step {
                    color: mix(self.mode, from, to, t),
                    kind: StepKind::Free,
                };
            }
            start = end;
        }
        ramp
    }

    pub fn colors(&self) -> Vec<Rgb> {
        self.ramp().into_iter().map(|step| step.color).collect()
    }

    /// Change la couleur d'une étape. Une étape intermédiaire se verrouille ;
    /// les extrémités sont les deux couleurs choisies.
    pub fn set_step_color(&mut self, index: usize, color: Rgb) {
        if index == 0 {
            self.from = color;
        } else if index + 1 == self.steps {
            self.to = color;
        } else if let Some(found) = self.anchor_position(index) {
            self.anchors[found].color = color;
        } else if index < self.steps {
            self.anchors.push(Anchor {
                index,
                of: self.steps - 1,
                color,
            });
        }
    }

    /// Verrouille une étape sur sa couleur actuelle, ou la libère. Sans effet
    /// sur les extrémités.
    pub fn toggle_lock(&mut self, index: usize) {
        if index == 0 || index + 1 >= self.steps {
            return;
        }
        if self.anchor_position(index).is_some() {
            // Les verrous masqués par celui-ci partent avec lui : sinon l'étape
            // resterait verrouillée, sur une autre couleur.
            let steps = self.steps;
            self.anchors.retain(|anchor| anchor.slot(steps) != index);
        } else {
            self.set_step_color(index, self.ramp()[index].color);
        }
    }

    /// Inverse le sens du dégradé, verrous compris.
    pub fn swap(&mut self) {
        std::mem::swap(&mut self.from, &mut self.to);
        for anchor in &mut self.anchors {
            anchor.index = anchor.of - anchor.index;
        }
    }

    /// Ramène une palette lue sur le disque dans les limites de l'application.
    pub fn sanitize(&mut self) {
        self.set_steps(self.steps);
        self.anchors
            .retain(|anchor| anchor.index > 0 && anchor.index < anchor.of && anchor.of < MAX_STEPS);
    }

    /// Quand plusieurs verrous visent la même étape, le plus proche l'emporte.
    /// Les autres sont conservés et reviennent quand la place le permet.
    fn anchor_position(&self, index: usize) -> Option<usize> {
        self.anchors
            .iter()
            .enumerate()
            .filter(|(_, anchor)| anchor.slot(self.steps) == index)
            .min_by(|(_, a), (_, b)| a.distance(self.steps).total_cmp(&b.distance(self.steps)))
            .map(|(position, _)| position)
    }

    fn anchor_at(&self, index: usize) -> Option<&Anchor> {
        self.anchor_position(index)
            .map(|position| &self.anchors[position])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgb = Rgb::new(255, 0, 0);
    const GREEN: Rgb = Rgb::new(0, 255, 0);
    const BLUE: Rgb = Rgb::new(0, 0, 255);

    fn gray(steps: usize) -> Palette {
        let mut palette = Palette::new(Rgb::BLACK, Rgb::WHITE);
        palette.mode = Mode::Rgb;
        palette.set_steps(steps);
        palette
    }

    fn locked(palette: &Palette) -> Vec<(usize, Rgb)> {
        let ramp = palette.ramp();
        let locks = ramp.iter().enumerate();
        locks
            .filter(|(_, step)| step.kind == StepKind::Locked)
            .map(|(index, step)| (index, step.color))
            .collect()
    }

    #[test]
    fn a_ramp_without_locks_is_a_plain_mix() {
        for mode in Mode::ALL {
            for easing in Easing::ALL {
                let palette = Palette {
                    mode,
                    easing,
                    ..Palette::default()
                };
                let expected: Vec<_> = (0..10)
                    .map(|i| mix(mode, palette.from, palette.to, easing.at(f64::from(i) / 9.)))
                    .collect();
                assert_eq!(palette.colors(), expected, "{mode:?} {easing:?}");
            }
        }
    }

    #[test]
    fn ends_are_marked_and_exact() {
        let ramp = Palette::default().ramp();
        assert_eq!(ramp.len(), 10);
        assert_eq!(
            (ramp[0].color.hex(), ramp[0].kind),
            ("#0EBEFF".into(), StepKind::End)
        );
        assert_eq!(
            (ramp[9].color.hex(), ramp[9].kind),
            ("#FF42B3".into(), StepKind::End)
        );
        assert!(ramp[1..9].iter().all(|step| step.kind == StepKind::Free));
    }

    #[test]
    fn a_locked_step_bends_its_neighbours() {
        let mut palette = gray(5);
        palette.set_step_color(2, RED);
        assert_eq!(
            palette.colors(),
            [
                Rgb::BLACK,
                Rgb::new(128, 0, 0),
                RED,
                Rgb::new(255, 128, 128),
                Rgb::WHITE
            ]
        );
        assert_eq!(locked(&palette), [(2, RED)]);
    }

    #[test]
    fn locking_a_step_on_its_own_color_changes_nothing_else() {
        for easing in Easing::ALL {
            let mut palette = Palette {
                easing,
                ..Palette::default()
            };
            let before = palette.colors();
            palette.toggle_lock(4);
            for (a, b) in palette.colors().iter().zip(&before) {
                let gap =
                    a.r.abs_diff(b.r)
                        .max(a.g.abs_diff(b.g))
                        .max(a.b.abs_diff(b.b));
                assert!(gap <= 1, "{easing:?} {} {}", a.hex(), b.hex());
            }
            palette.toggle_lock(4);
            assert_eq!(palette.colors(), before);
        }
    }

    #[test]
    fn editing_an_end_changes_the_chosen_color() {
        let mut palette = Palette::default();
        palette.set_step_color(0, RED);
        palette.set_step_color(9, BLUE);
        assert_eq!((palette.from, palette.to), (RED, BLUE));
        assert!(palette.anchors.is_empty());
        palette.toggle_lock(0);
        palette.toggle_lock(9);
        palette.toggle_lock(500);
        palette.set_step_color(500, GREEN);
        assert!(palette.anchors.is_empty());
    }

    #[test]
    fn locks_survive_a_change_in_the_number_of_steps() {
        let mut palette = gray(10);
        for index in 1..9 {
            palette.set_step_color(index, Rgb::new(index as u8, 0, 0));
        }
        let before = locked(&palette);
        for steps in MIN_STEPS..=MAX_STEPS {
            palette.set_steps(steps);
            assert_eq!(palette.ramp().len(), steps);
            palette.set_steps(10);
            assert_eq!(locked(&palette), before, "{steps}");
        }
    }

    #[test]
    fn crowded_locks_wait_for_room() {
        let mut palette = gray(17);
        palette.set_step_color(2, RED);
        palette.set_step_color(9, GREEN);
        palette.set_step_color(14, BLUE);
        palette.set_steps(3);
        // Une seule étape intermédiaire : la plus proche du milieu gagne.
        assert_eq!(locked(&palette), [(1, GREEN)]);
        palette.set_steps(17);
        assert_eq!(locked(&palette), [(2, RED), (9, GREEN), (14, BLUE)]);
    }

    #[test]
    fn unlocking_a_crowded_step_frees_it() {
        let mut palette = gray(17);
        palette.set_step_color(8, RED);
        palette.set_step_color(9, GREEN);
        palette.set_steps(3);
        palette.toggle_lock(1);
        assert_eq!(locked(&palette), []);
    }

    #[test]
    fn swapping_twice_is_neutral() {
        let mut palette = gray(10);
        palette.set_step_color(3, RED);
        let before = palette.clone();
        palette.swap();
        assert_eq!((palette.from, palette.to), (Rgb::WHITE, Rgb::BLACK));
        assert_eq!(locked(&palette), [(6, RED)]);
        palette.swap();
        assert_eq!(palette, before);
    }

    #[test]
    fn steps_stay_in_range() {
        let mut palette = Palette::default();
        palette.set_steps(0);
        assert_eq!(palette.ramp().len(), MIN_STEPS);
        palette.set_steps(900);
        assert_eq!(palette.ramp().len(), MAX_STEPS);
    }
}

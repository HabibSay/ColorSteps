//! Géométrie de la loupe dessinée sous Windows.

/// Rectangle en pixels d'écran, bords droit et bas exclus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Coin supérieur gauche de la loupe : en bas à droite du curseur, ou de
/// l'autre côté quand elle sortirait de l'écran.
pub fn origin(cursor: (i32, i32), size: (i32, i32), gap: i32, screen: Area) -> (i32, i32) {
    let place = |at: i32, size: i32, min: i32, max: i32| {
        let after = at + gap;
        let start = if after + size <= max {
            after
        } else {
            at - gap - size
        };
        start.clamp(min, (max - size).max(min))
    };
    (
        place(cursor.0, size.0, screen.left, screen.right),
        place(cursor.1, size.1, screen.top, screen.bottom),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Area = Area {
        left: -1920,
        top: 0,
        right: 0,
        bottom: 1080,
    };

    #[test]
    fn follows_the_cursor_then_flips_at_the_edges() {
        let at = |x, y| origin((x, y), (100, 120), 20, SCREEN);
        assert_eq!(at(-1000, 500), (-980, 520));
        assert_eq!(at(-50, 500), (-170, 520));
        assert_eq!(at(-1000, 1070), (-980, 930));
        assert_eq!(at(-1, 1079), (-121, 939));
        assert_eq!(at(-1920, 0), (-1900, 20));
    }

    #[test]
    fn never_leaves_the_screen_nor_covers_the_cursor() {
        for x in (-1920..0).step_by(7) {
            for y in (0..1080).step_by(7) {
                let (left, top) = origin((x, y), (100, 120), 20, SCREEN);
                assert!(left >= -1920 && left + 100 <= 0 && top >= 0 && top + 120 <= 1080);
                let covers = (left..left + 100).contains(&x) && (top..top + 120).contains(&y);
                assert!(!covers, "{x},{y}");
            }
        }
    }
}

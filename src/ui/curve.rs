//! Tracé d'une courbe de progression.

use crate::color::Easing;
use gpui_kit::{Hsla, IntoElement, PathBuilder, Styled, canvas, point, px};

const SEGMENTS: usize = 32;

pub fn curve(easing: Easing, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let mut path = PathBuilder::stroke(px(2.));
            for i in 0..=SEGMENTS {
                let t = i as f64 / SEGMENTS as f64;
                let at = point(
                    bounds.left() + bounds.size.width * t as f32,
                    bounds.bottom() - bounds.size.height * easing.at(t) as f32,
                );
                if i == 0 {
                    path.move_to(at);
                } else {
                    path.line_to(at);
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size_full()
}

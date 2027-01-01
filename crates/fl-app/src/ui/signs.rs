//! The signs of what plays and stops, filled as those of the rest of the
//! family, so that they are read from afar (U59).

use egui::{
    Atom, Atoms, Button, Color32, IdSalt, Painter, Pos2, Rect, Response, Shape, Stroke, Ui, Vec2,
    pos2, vec2,
};

/// The signs of the buttons of one cue.
pub(super) const SMALL: f32 = 11.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sign {
    Play,
    Pause,
    Stop,
    /// It goes down, and then stops.
    FadeStop,
}

impl Sign {
    /// What the stop of a cue does when it is pressed: it fades, and cuts one
    /// that already fades (R31).
    pub fn of_stop(fade_ms: u32, stopping: bool) -> Self {
        if stopping || fade_ms == 0 {
            Self::Stop
        } else {
            Self::FadeStop
        }
    }

    /// A button with it, and `text` after it if there is some.
    pub fn button(self, ui: &mut Ui, text: &str) -> Response {
        let id = IdSalt::new("sign");
        let place = Atom::custom(id, vec2(SMALL * 1.25, SMALL));
        let mut atoms = Atoms::new(place);
        if !text.is_empty() {
            atoms.push_right(text.to_owned());
        }
        let shown = Button::new(atoms).atom_ui(ui);
        if let Some(rect) = shown.rect(id) {
            let colour = ui.style().interact(&shown.response).text_color();
            self.paint(ui.painter(), rect.center(), SMALL, colour);
        }
        shown.response
    }

    /// In the middle of `place`, as tall as `side`.
    pub fn paint(self, painter: &Painter, place: Pos2, side: f32, colour: Color32) {
        let side = side.round();
        let size = match self {
            Self::FadeStop => vec2(side * 1.25, side),
            _ => Vec2::splat(side),
        };
        // On whole points, so that the edges are sharp.
        let min = (place - size / 2.0).round();
        let rect = Rect::from_min_size(min, size);
        let at = |x: f32, y: f32| pos2(rect.left() + x * size.x, rect.top() + y * size.y);
        let filled = |points: Vec<Pos2>| {
            painter.add(Shape::convex_polygon(points, colour, Stroke::NONE));
        };
        match self {
            Self::Play => filled(vec![at(0.1, 0.0), at(1.0, 0.5), at(0.1, 1.0)]),
            Self::Pause => {
                let bar = (side * 0.32).round();
                let bar = vec2(bar, side);
                let right = pos2(rect.right() - bar.x, rect.top());
                for min in [rect.min, right] {
                    painter.rect_filled(Rect::from_min_size(min, bar), 0.0, colour);
                }
            }
            Self::Stop => {
                painter.rect_filled(rect, 0.0, colour);
            }
            Self::FadeStop => filled(vec![at(0.0, 1.0), at(0.0, 0.0), at(0.4, 0.0), at(1.0, 1.0)]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Sign;

    #[test]
    fn u59_the_sign_of_a_stop_says_if_it_fades_or_cuts() {
        assert_eq!(Sign::of_stop(3000, false), Sign::FadeStop);
        assert_eq!(Sign::of_stop(3000, true), Sign::Stop, "pressed again");
        assert_eq!(Sign::of_stop(0, false), Sign::Stop, "without a fade");
    }
}

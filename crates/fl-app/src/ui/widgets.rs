//! Pieces that several parts of the screen use.

use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align2, Color32, DragValue, FontId, Painter, PointerButton, Rect, Response, Role, Sense,
    Stroke, StrokeKind, Ui, WidgetInfo, pos2,
};
use fl_model::Level;

use super::theme;

/// `03:20`, or `1:03:20`.
pub fn time(secs: f64) -> String {
    // The value is small and positive.
    let secs = secs.clamp(0.0, 1.0e9) as u64;
    let (hours, minutes, secs) = (secs / 3600, secs / 60 % 60, secs % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes:02}:{secs:02}")
    }
}

/// What is left, which is 0 only at the end.
pub fn remaining(length: f64, position: f64) -> String {
    format!("-{}", time((length - position).max(0.0).ceil()))
}

/// The time of a fade, which may be shorter than a second.
pub fn short_time(ms: u32) -> String {
    let secs = f64::from(ms) / 1000.0;
    if ms.is_multiple_of(1000) {
        time(secs)
    } else {
        format!("{secs} s")
    }
}

pub fn decibels(level: Level) -> String {
    if level.db() <= Level::OFF.db() {
        "-∞ dB".to_owned()
    } else {
        format!("{:.1} dB", level.db())
    }
}

/// A time of the day, in seconds since midnight.
pub fn day_time(secs: u32) -> String {
    let (hours, minutes) = (secs / 3600, secs / 60 % 60);
    format!("{hours:02}:{minutes:02}:{:02}", secs % 60)
}

/// The time of day.
pub fn clock() -> String {
    let now = jiff::ZonedDateTime::now();
    format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second())
}

/// The date.
pub fn day() -> String {
    jiff::ZonedDateTime::now().date().to_string()
}

/// Whether a control of the show was just used. It acts when the button goes
/// down, not when it is let go, as every sound desk.
pub fn pressed(ui: &Ui, response: &Response) -> bool {
    let (down, up) = ui.input(|i| {
        let pointer = &i.pointer;
        (
            pointer.button_pressed(PointerButton::Primary),
            pointer.button_released(PointerButton::Primary),
        )
    });
    // The keyboard and assistive technology click without a pointer.
    (down && response.contains_pointer()) || (response.clicked() && !up)
}

/// One line that ends in an ellipsis when it does not fit. Returns its width.
pub fn line(
    painter: &Painter,
    rect: Rect,
    align: Align2,
    text: &str,
    font: FontId,
    colour: Color32,
) -> f32 {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, colour);
    job.wrap = TextWrapping::truncate_at_width(rect.width().max(0.0));
    let galley = painter.layout_job(job);
    let size = galley.size();
    painter.galley(align.align_size_within_rect(size, rect).min, galley, colour);
    size.x
}

pub struct Look {
    pub fill: Color32,
    pub hover: Color32,
    pub text: Color32,
    pub border: Color32,
}

/// One of the big controls of the show.
pub fn big_button(
    ui: &Ui,
    rect: Rect,
    title: (&str, FontId),
    caption: &str,
    look: &Look,
) -> Response {
    let id = ui.scope_id().with(title.0);
    let response = ui.interact(rect, id, Sense::click());
    let name = title.0.to_owned();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
    let painter = ui.painter();
    let fill = if response.hovered() {
        look.hover
    } else {
        look.fill
    };
    painter.rect_filled(rect, 0.0, fill);
    let border = if response.has_focus() {
        Stroke::new(2.0, theme::ACCENT_300)
    } else {
        Stroke::new(1.0, look.border)
    };
    painter.rect_stroke(rect, 0.0, border, StrokeKind::Inside);
    let inside = rect.shrink2(egui::vec2(6.0, 12.0));
    let font = whole_words(painter, title.0, title.1, inside.width());
    let mut job = LayoutJob::simple(title.0.to_owned(), font, look.text, inside.width());
    job.halign = egui::Align::Center;
    let title = painter.layout_job(job);
    let small = painter.layout_no_wrap(caption.to_owned(), theme::font(13.0), look.text);
    let height = match caption {
        "" => title.size().y,
        _ => title.size().y + 6.0 + small.size().y,
    };
    let top = rect.center().y - height / 2.0;
    let below = top + title.size().y + 6.0;
    painter.galley(pos2(rect.center().x, top), title, look.text);
    let left = rect.center().x - small.size().x / 2.0;
    painter.galley(pos2(left, below), small, look.text);
    response
}

/// `font`, or a smaller one if the longest word of `text` does not fit in
/// `width`: a word cut in two is hard to read.
fn whole_words(painter: &Painter, text: &str, font: FontId, width: f32) -> FontId {
    let wide = |word: &str| {
        let word = painter.layout_no_wrap(word.to_owned(), font.clone(), Color32::WHITE);
        word.size().x
    };
    let widest = text.split_whitespace().map(wide).fold(0.0, f32::max);
    // A little less, as the sizes of the letters are rounded.
    let fits = (font.size * width / widest.max(1.0) * 0.98).floor();
    let size = if widest > width {
        fits.max(8.0)
    } else {
        font.size
    };
    FontId { size, ..font }
}

/// Says a text that is painted, for assistive technology (U5). `part` names it
/// among those of the same place.
pub fn say(ui: &Ui, rect: Rect, part: &str, text: &str) {
    let response = ui.interact(rect, ui.scope_id().with(part), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
}

/// A number that is typed, or dragged with the pointer. A finger that goes over
/// it scrolls, and never changes it (U58).
pub fn number(ui: &mut Ui, value: DragValue<'_>) -> Response {
    if !theme::is_for_fingers(ui.ctx()) {
        return ui.add(value);
    }
    let response = ui.add(value.speed(0.0));
    if response.dragged() {
        scroll(ui, response.drag_delta());
    }
    response
}

/// Takes what scrolls with the finger.
pub fn scroll(ui: &Ui, by: egui::Vec2) {
    ui.scroll_with_delta_animation(by, egui::style::ScrollAnimation::none());
}

/// A button with a sign alone, never narrower than it is tall.
pub fn sign(ui: &Ui, sign: &str) -> egui::Button<'static> {
    let side = ui.spacing().interact_size.y;
    egui::Button::new(sign.to_owned()).min_size(egui::Vec2::splat(side))
}

/// Some choices side by side, as wide as all the room: a long text takes more
/// lines. Returns the one that is chosen now.
pub fn tabs<T: Copy + PartialEq>(ui: &mut Ui, now: T, all: &[(T, String)]) -> Option<T> {
    const GAP: f32 = 4.0;
    let count = all.len().max(1) as f32;
    let wide = ((ui.available_width() - GAP * (count - 1.0)) / count).floor();
    let painter = ui.painter().clone();
    let texts = all.iter().map(|(tab, text)| {
        let colour = if *tab == now {
            theme::TEXT
        } else {
            theme::NEUTRAL_200
        };
        let font = whole_words(&painter, text, theme::font(13.0), wide - 10.0);
        let mut job = LayoutJob::simple(text.clone(), font, colour, wide - 10.0);
        job.halign = egui::Align::Center;
        painter.layout_job(job)
    });
    let texts: Vec<_> = texts.collect();
    let tall = texts.iter().map(|text| text.size().y).fold(0.0, f32::max);
    let size = egui::vec2(wide, (tall + 14.0).max(44.0));
    let mut chosen = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        for ((tab, name), text) in all.iter().zip(texts) {
            let (rect, response) = ui.allocate_exact_size(size, Sense::click());
            let is_now = *tab == now;
            response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_now, name));
            let (fill, line) = match is_now {
                true => (theme::ACCENT_900, theme::ACCENT_300),
                false => (theme::NEUTRAL_900, theme::NEUTRAL_700),
            };
            painter.rect_filled(rect, 0.0, fill);
            let line = match response.has_focus() {
                true => Stroke::new(2.0, theme::ACCENT_300),
                false => Stroke::new(1.0, line),
            };
            painter.rect_stroke(rect, 0.0, line, StrokeKind::Inside);
            let top = rect.center().y - text.size().y / 2.0;
            painter.galley(pos2(rect.center().x, top), text, theme::TEXT);
            if response.clicked() {
                chosen = Some(*tab);
            }
        }
    });
    chosen
}

/// The small title over a field.
pub fn field_label(ui: &mut Ui, text: &str) -> egui::Id {
    let text = egui::RichText::new(text).font(theme::font(13.0));
    ui.label(text.color(theme::NEUTRAL_400)).id
}

pub fn heading(ui: &mut Ui, text: &str) {
    ui.label(egui::RichText::new(text).font(theme::semibold(20.0)));
}

pub fn subheading(ui: &mut Ui, text: &str) {
    ui.add_space(10.0);
    let text = egui::RichText::new(text).font(theme::semibold(13.0));
    ui.label(text.color(theme::ACCENT_300));
}

pub fn note(ui: &mut Ui, text: &str) {
    let text = egui::RichText::new(text).font(theme::font(13.0));
    ui.add(egui::Label::new(text.color(theme::NEUTRAL_400)).wrap());
}

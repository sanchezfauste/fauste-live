//! The list of cues, parted into scenes (U7). Only what is seen is drawn.

use egui::{Align2, Color32, Popup, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_engine::director::Looping;
use fl_model::{
    Colour, Command, Cue, CueId, CueKind, Edit, FadeCue, GoToCue, GroupCue, LeaveCue, Level, Row,
    Scene, ScreenText, StillCue, StopCue, StopTarget, Then, WaitCue,
};

use super::clocks::Clocks;
use super::screen::{Place, Request, Screen, Selected};
use super::several::ToAll;
use super::signs::Sign;
use super::view::{Folded, Folds, full_name, name_of, shown};
use super::{theme, widgets};

const ROW: f32 = 34.0;
/// The same for a finger.
const TOUCH_ROW: f32 = 48.0;
/// A narrower list has only the name and the time.
const NARROW: f32 = 560.0;
/// A narrower one does not have the column of the outputs.
const ROOMY: f32 = 760.0;
const HEADER: f32 = 28.0;
/// The sign of the notes, and the least that is worth to be read of them.
const NOTE: f32 = 22.0;
/// How far to the right what a group holds is.
const INSIDE: f32 = 16.0;
const NOTES: f32 = 80.0;

/// A row, as it is drawn.
struct Line {
    selected: Selected,
    depth: u8,
    /// How many groups hold it here, and the name of the inner one (U43).
    inside: (usize, Option<String>),
    number: String,
    name: String,
    kind: String,
    time: String,
    /// The outputs, or the cue that it acts on, and whether it is missing.
    target: (String, bool),
    colour: Option<Color32>,
    standby: bool,
    sounding: bool,
    /// It is on the screen.
    shown: bool,
    /// It sounds, but it waits where it is (R88).
    paused: bool,
    broken: bool,
    /// A play asked for it, and it is loading.
    asked: bool,
    /// It was turned off (R94).
    off: bool,
    /// The cue on which it acts, or where a jump leads (U29).
    leads: Option<CueId>,
    /// What it waits, and what comes after it (U15).
    chain: Option<Chain>,
    /// The same times in their columns (U53).
    clocks: Clocks,
    sign: &'static str,
    /// What the operator wrote, in one line.
    notes: String,
    /// Of a scene: whether it is folded, and what it hides.
    scene: Option<Option<Folded>>,
    /// The same of a group with cues under it.
    group: Option<Option<Folded>>,
}

/// What surrounds a cue.
#[derive(Default)]
pub(super) struct Chain {
    /// With signs.
    whole: String,
    /// Those that have no column.
    rest: String,
    pub words: String,
}

/// Where each column is.
struct Columns {
    number: Rect,
    sign: Rect,
    kind: Rect,
    name: Rect,
    before: Rect,
    time: Rect,
    after: Rect,
    /// Empty where there is little room.
    target: Rect,
}

impl Columns {
    fn of(row: Rect) -> Self {
        let column = |left: f32, right: f32| {
            Rect::from_min_max(
                pos2(row.left() + left, row.top()),
                pos2(row.left() + right.max(left), row.bottom()),
            )
        };
        let width = row.width();
        if width < NARROW {
            let none = column(width, width);
            return Self {
                number: column(10.0, 58.0),
                sign: column(56.0, 80.0),
                name: column(82.0, width - 76.0),
                kind: none,
                before: none,
                after: none,
                time: column(width - 72.0, width - 8.0),
                target: none,
            };
        }
        // In a narrow list the name is what matters.
        let (before, time, after, target) = if width < ROOMY {
            (58.0, 64.0, 66.0, 0.0)
        } else {
            (64.0, 116.0, 78.0, if width < 940.0 { 130.0 } else { 170.0 })
        };
        let targets = width - target;
        let afters = targets - 14.0 - after;
        let times = afters - 14.0 - time;
        let befores = times - 14.0 - before;
        Self {
            number: column(12.0, 74.0),
            sign: column(74.0, 100.0),
            kind: column(102.0, 124.0),
            name: column(130.0, befores - 10.0),
            before: column(befores, befores + before),
            time: column(times, times + time),
            after: column(afters, afters + after),
            target: column(targets, width - 10.0),
        }
    }
}

impl Screen {
    pub(super) fn kind_name(&self, kind: &CueKind) -> String {
        match kind {
            CueKind::Audio(audio) if audio.picture.is_some() => self.tr.t("kind-video"),
            CueKind::Audio(_) => self.tr.t("kind-audio"),
            CueKind::Still(still) if still.is_black() => self.tr.t("kind-black"),
            CueKind::Still(still) if still.words().is_some() => self.tr.t("kind-text"),
            CueKind::Still(_) => self.tr.t("kind-picture"),
            CueKind::Fade(_) => self.tr.t("kind-fade"),
            CueKind::Stop(_) => self.tr.t("kind-stop"),
            CueKind::Leave(_) => self.tr.t("kind-leave"),
            CueKind::Wait(_) => self.tr.t("kind-wait"),
            CueKind::Group(_) => self.tr.t("kind-group"),
            CueKind::GoTo(_) => self.tr.t("kind-go-to"),
            CueKind::Message(_) => self.tr.t("kind-message"),
        }
    }

    pub(super) fn kind_sign(kind: &CueKind) -> &'static str {
        match kind {
            CueKind::Audio(audio) if audio.picture.is_some() => icon::FILM_STRIP,
            CueKind::Audio(_) => icon::MUSIC_NOTE,
            CueKind::Still(still) if still.is_black() => icon::MONITOR,
            CueKind::Still(still) if still.words().is_some() => icon::TEXT_T,
            CueKind::Still(_) => icon::IMAGE,
            CueKind::Fade(_) => icon::FADERS_HORIZONTAL,
            CueKind::Stop(_) => icon::STOP_CIRCLE,
            CueKind::Leave(_) => icon::SIGN_OUT,
            CueKind::Wait(_) => icon::TIMER,
            CueKind::Group(_) => icon::FOLDER_SIMPLE,
            CueKind::GoTo(_) => icon::ARROW_BEND_UP_RIGHT,
            CueKind::Message(_) => icon::PAPER_PLANE_TILT,
        }
    }

    /// How long it is, or what is left of it.
    pub(super) fn time_text(&self, cue: &Cue) -> String {
        if let Some(timer) = self.view.timer(cue.id)
            && self.view.voice(cue.id).is_none()
        {
            return widgets::remaining(timer.left_secs, 0.0);
        }
        self.own_time(cue)
    }

    /// The same, without what is left until it is fired.
    pub(super) fn own_time(&self, cue: &Cue) -> String {
        match &cue.kind {
            CueKind::Audio(_) => match (self.view.voice(cue.id), self.view.span(cue.id)) {
                (Some(voice), _) if voice.looping == Looping::Yes => "∞".to_owned(),
                (Some(voice), Some((_, end))) => widgets::remaining(end, voice.position_secs),
                (Some(voice), None) => widgets::time(voice.position_secs),
                (None, Some((from, to))) => widgets::time(to - from),
                (None, None) => String::new(),
            },
            CueKind::Fade(fade) => widgets::short_time(fade.duration_ms),
            CueKind::Stop(StopCue { fade_ms: 0, .. }) => self.tr.t("time-cut"),
            CueKind::Stop(stop) => widgets::short_time(stop.fade_ms),
            CueKind::Wait(wait) => widgets::short_time(wait.duration_ms),
            CueKind::Still(StillCue { fade_ms: 0, .. }) => String::new(),
            CueKind::Still(still) => widgets::short_time(still.fade_ms),
            CueKind::Leave(_) | CueKind::Group(_) | CueKind::GoTo(_) | CueKind::Message(_) => {
                String::new()
            }
        }
    }

    /// Where it sounds, or what it acts on, and whether that is missing.
    pub(super) fn target_text(&self, cue: &Cue) -> (String, bool) {
        let target = |id: CueId| match self.view.short_name(id) {
            Some(name) => (format!("→ {name}"), false),
            None => (format!("→ {}", self.tr.t("target-missing")), true),
        };
        match &cue.kind {
            CueKind::Audio(audio) => {
                let outputs = self.view.show.outputs.iter();
                let on = outputs.filter(|o| audio.sends.iter().any(|send| send.output == o.id));
                let names: Vec<&str> = on.map(|output| output.name.as_str()).collect();
                if names.is_empty() {
                    (self.tr.t("target-no-output"), true)
                } else {
                    (names.join(", "), false)
                }
            }
            CueKind::Fade(fade) => target(fade.target),
            CueKind::Leave(leave) => target(leave.target),
            CueKind::GoTo(jump) => {
                let (name, _) = target(jump.target);
                (name, self.view.show.position(jump.target).is_none())
            }
            CueKind::Message(message) => {
                let control = &self.view.config.control;
                let fails = message.way(control, &self.view.midi_outputs).is_err();
                let to = match message.to.is_empty() {
                    true => self.tr.t("target-missing"),
                    false => message.to.clone(),
                };
                (format!("→ {to}"), fails)
            }
            CueKind::Wait(_) | CueKind::Still(_) => (String::new(), false),
            CueKind::Group(group) => {
                let gone = |id: &CueId| self.view.show.cue(*id).is_none();
                let text = self.tr.tn("scene-cues", group.cues.len());
                (text, group.cues.is_empty() || group.cues.iter().any(gone))
            }
            CueKind::Stop(stop) => match stop.target {
                StopTarget::Cue(id) => target(id),
                StopTarget::All => (self.tr.t("target-all"), false),
            },
        }
    }

    fn row_height(&self) -> f32 {
        if self.touch { TOUCH_ROW } else { ROW }
    }

    pub(super) fn folds(&self) -> Folds {
        Folds {
            scenes: self.folded.clone(),
            groups: self.folded_groups.clone(),
        }
    }

    pub(super) fn list(&mut self, ui: &mut Ui) {
        self.rows_seen = Some(ui.max_rect());
        let height = self.row_height();
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        self.find_bar(ui);
        let area = ui.available_rect_before_wrap();
        if area.width() >= NARROW {
            let header = Rect::from_min_size(area.min, vec2(area.width(), HEADER));
            ui.allocate_rect(header, Sense::hover());
            self.header(ui, header);
        }
        let area = ui.available_rect_before_wrap();

        let folded = self.folds();
        let (show, state) = (self.view.show.clone(), self.view.state.clone());
        let shown = shown(&show, &state, &folded);
        let blocks = show.blocks();
        if !self.marked.cues.is_empty() {
            let cues = shown.iter().filter_map(|row| match row.row {
                Row::Cue(cue) => Some(cue.id),
                Row::Scene(_) => None,
            });
            self.keep_marks(&cues.collect());
        }
        let total = show.rows().count();
        if shown.is_empty() {
            let text = match self.touch {
                true => self.tr.t("list-empty-touch"),
                false => self.tr.t("list-empty"),
            };
            let font = theme::font(17.0);
            let center = Align2::CENTER_CENTER;
            widgets::line(ui.painter(), area, center, &text, font, theme::NEUTRAL_500);
            widgets::say(ui, area, "empty", &text);
            self.drop_hint(ui, area);
            return;
        }

        // The rows are built only for what is seen, so the places are found
        // before.
        let place = |wanted: Selected| {
            shown.iter().position(|row| match (row.row, wanted) {
                (Row::Cue(cue), Selected::Cue(id)) => cue.id == id,
                (Row::Scene(scene), Selected::Scene(id)) => scene.id == id,
                _ => false,
            })
        };
        let mut scroll = ScrollArea::vertical().id_salt("list").auto_shrink(false);
        let revealed = self.reveal.and_then(place).map(|row| row as f32 * height);
        if let Some(top) = revealed {
            let (offset, seen) = self.list_seen;
            // With the next one, that the operator also wants to see.
            let bottom = top + 2.0 * height;
            let standby = self.view.state.standby.map(Selected::Cue);
            let leads = self.looks_ahead && self.reveal == standby;
            if leads && seen > 0.0 && (top < offset || bottom > offset + seen / 2.0) {
                // Under the one before it, with all that comes after it.
                scroll = scroll.vertical_scroll_offset((top - height).max(0.0));
            } else if seen > 0.0 && top < offset {
                scroll = scroll.vertical_scroll_offset(top);
            } else if seen > 0.0 && bottom > offset + seen {
                scroll = scroll.vertical_scroll_offset(bottom - seen);
            }
        }
        let rows = shown.len();
        let ends: Vec<usize> = shown.iter().map(|row| row.index).collect();
        let mut lines: Vec<Line> = Vec::new();
        let output = scroll.show_rows(ui, height, rows, |ui, range| {
            let first = range.start;
            for row in shown.get(range).unwrap_or_default() {
                lines.push(match row.row {
                    Row::Cue(cue) => {
                        let inside = blocks.get(row.index).copied().unwrap_or_default();
                        let mut line = self.cue_line(cue, row.depth, inside);
                        let next = blocks.get(row.index + 1).map_or(0, |(held, _)| *held);
                        line.group =
                            (next > inside.0 || row.folded.is_some()).then_some(row.folded);
                        line
                    }
                    Row::Scene(scene) => scene_line(scene, row.folded),
                });
            }
            let mut asked = Vec::new();
            for line in &lines {
                let size = vec2(ui.available_width(), height);
                // A finger that moves scrolls the list.
                let sense = match self.touch {
                    true => Sense::click(),
                    false => Sense::click_and_drag(),
                };
                let (rect, response) = ui.allocate_exact_size(size, sense);
                self.draw(ui, rect, line);
                self.attend(ui, rect, &response, line, &mut asked);
            }
            (first, ui.min_rect(), asked)
        });
        let was_seen = self.list_seen.1 > 0.0;
        let (offset, seen) = (output.state.clamped_offset().y, output.inner_rect.height());
        self.list_seen = (offset, seen);
        // A row that was just added is past the end that the area knew.
        let is_in = |top: f32| top + 1.0 > offset && top + height < offset + seen + 1.0;
        if was_seen && revealed.is_none_or(|top| is_in(top) || seen < 2.0 * height) {
            self.reveal = None;
            self.looks_ahead = false;
        } else if self.reveal.is_some() {
            ui.ctx().request_repaint();
        }
        let (first, seen, asked) = output.inner;
        self.drag(ui, seen, first, &ends, total);
        for asked in asked {
            self.attend_menu(ui, asked);
        }
        self.drop_hint(ui, area);
    }

    fn header(&self, ui: &Ui, rect: Rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0, theme::SURFACE);
        let columns = Columns::of(rect);
        let texts = [
            (columns.number, "column-number", Align2::LEFT_CENTER),
            (columns.name, "column-cue", Align2::LEFT_CENTER),
            (columns.before, "column-before", Align2::RIGHT_CENTER),
            (columns.time, "column-time", Align2::RIGHT_CENTER),
            (columns.after, "column-after", Align2::RIGHT_CENTER),
            (columns.target, "column-target", Align2::LEFT_CENTER),
        ];
        for (place, key, align) in texts {
            if place.width() < 12.0 {
                continue;
            }
            let (text, font) = (self.tr.t(key), theme::font(12.0));
            widgets::line(painter, place, align, &text, font, theme::NEUTRAL_400);
        }
    }

    /// Where the files that are being dragged will go.
    pub(super) fn drop_hint(&self, ui: &Ui, area: Rect) {
        if ui.input(|i| !i.raw.hovered_files.is_empty()) {
            let stroke = Stroke::new(3.0, theme::ACCENT_300);
            ui.painter()
                .rect_stroke(area, 0.0, stroke, StrokeKind::Inside);
        }
    }

    fn cue_line(&self, cue: &Cue, depth: u8, inside: (usize, Option<CueId>)) -> Line {
        let holder = inside.1.and_then(|id| self.view.show.cue(id));
        Line {
            selected: Selected::Cue(cue.id),
            depth,
            inside: (inside.0, holder.map(full_name)),
            number: cue.number.clone(),
            name: name_of(cue),
            kind: self.kind_name(&cue.kind),
            time: self.time_text(cue),
            target: self.target_text(cue),
            colour: cue.colour.map(theme::colour),
            standby: self.view.state.standby == Some(cue.id),
            sounding: self.view.voice(cue.id).is_some(),
            shown: self.view.projected() == Some(cue.id),
            paused: self.view.voice(cue.id).is_some_and(|voice| voice.paused),
            broken: self.view.broken(cue.id).is_some(),
            asked: self.view.state.asked == Some(cue.id),
            off: cue.off,
            leads: match cue.kind {
                CueKind::GoTo(jump) => Some(jump.target),
                CueKind::Fade(ref fade) => Some(fade.target),
                CueKind::Leave(leave) => Some(leave.target),
                CueKind::Stop(stop) => match stop.target {
                    StopTarget::Cue(target) => Some(target),
                    StopTarget::All => None,
                },
                _ => None,
            },
            chain: self.chain_text(cue),
            clocks: self.clocks(cue),
            sign: Self::kind_sign(&cue.kind),
            notes: cue.notes.split_whitespace().collect::<Vec<_>>().join(" "),
            scene: None,
            group: None,
        }
    }

    /// The signs of what a cue waits and of what comes after it, and the same
    /// in words.
    pub(super) fn chain_text(&self, cue: &Cue) -> Option<Chain> {
        let mut signs = Vec::new();
        // Those that have a column.
        let mut timed = Vec::new();
        let mut words = Vec::new();
        if let Some(at) = cue.time() {
            let time = widgets::day_time(at);
            words.push(self.tr.ta("row-at", &[("time", &time)]));
            signs.push(format!("{} {time}", icon::CLOCK));
        }
        if cue.wait_ms > 0 {
            let time = widgets::short_time(cue.wait_ms);
            words.push(self.tr.ta("row-waits", &[("time", &time)]));
            timed.push(signs.len());
            signs.push(format!("{} {time}", icon::TIMER));
        }
        if let CueKind::Group(group) = &cue.kind {
            let (sign, key) = match group.order {
                Some(_) => (icon::LIST_NUMBERS, "group-in-order"),
                None => (icon::STACK, "group-at-once"),
            };
            words.push(self.tr.t(key));
            let times = group.order.map_or(1, |order| order.times);
            signs.push(match times {
                0 => format!("{sign} ∞"),
                1 => sign.to_owned(),
                times => format!("{sign} ×{times}"),
            });
        }
        if let CueKind::Audio(audio) = &cue.kind
            // With **At GO** its sign says it.
            && cue.then != Then::AtGo
            && !audio.part.loops.is_empty()
        {
            let loops = &audio.part.loops;
            let times = loops.iter().map(|l| match l.times {
                Some(times) => format!("×{times}"),
                None => "∞".to_owned(),
            });
            let mut times: Vec<String> = times.collect();
            if times.len() > 3 {
                times.truncate(3);
                times.push("…".to_owned());
            }
            signs.push(format!("{} {}", icon::REPEAT, times.join(" ")));
            words.push(self.tr.tn("row-loops", loops.len()));
            if loops.iter().any(|l| l.times.is_none()) {
                words.push(self.tr.t("row-until-left"));
            }
        }
        let (sign, key, ms) = match cue.then {
            Then::Nothing => ("", "", 0),
            Then::Continue { after_ms } => (icon::ARROW_DOWN, "then-continue", after_ms),
            Then::Follow { after_ms } => (icon::ARROW_LINE_DOWN, "then-follow", after_ms),
            Then::AtGo => (icon::REPEAT, "row-at-go", 0),
        };
        if !key.is_empty() {
            words.push(self.tr.t(key));
            timed.push(signs.len());
            signs.push(match ms {
                _ if cue.then == Then::AtGo => format!("{sign} GO"),
                0 => sign.to_owned(),
                ms => format!("{sign} {}", widgets::short_time(ms)),
            });
        }
        if matches!(&cue.kind, CueKind::Audio(audio) if audio.clears.is_some()) {
            signs.push(icon::HAND_PALM.to_owned());
            words.push(self.tr.t("row-clears"));
        }
        let mut rest = signs.clone();
        for place in timed.into_iter().rev() {
            rest.remove(place);
        }
        (!signs.is_empty()).then(|| Chain {
            whole: signs.join("  "),
            rest: rest.join("  "),
            words: words.join(", "),
        })
    }

    /// What a row says to assistive technology: all that the colours say.
    fn spoken(&self, line: &Line) -> String {
        let mut parts = vec![format!("{} {}", line.number, line.name).trim().to_owned()];
        if let Some(folded) = line.scene {
            parts.push(self.tr.t("kind-scene"));
            if let Some(folded) = folded {
                parts.push(self.tr.tn("scene-cues", folded.cues));
            }
        }
        if let Some(Some(folded)) = line.group {
            parts.push(self.tr.t("row-folded"));
            for (is, key) in [
                (folded.standby, "row-standby"),
                (folded.sounding, "row-sounding"),
            ] {
                if is {
                    parts.push(self.tr.t(key));
                }
            }
        }
        parts.extend([line.kind.clone(), line.time.clone(), line.target.0.clone()]);
        if let Some(chain) = &line.chain {
            parts.push(chain.words.clone());
        }
        if let Some(group) = &line.inside.1 {
            parts.push(self.tr.ta("row-in-group", &[("group", group)]));
        }
        parts.push(line.notes.clone());
        for (is, key) in [
            (line.standby, "row-standby"),
            (line.sounding, "row-sounding"),
            (line.shown, "row-shown"),
            (line.broken, "row-broken"),
            (line.off, "row-off"),
            (line.paused, "row-paused"),
        ] {
            if is {
                parts.push(self.tr.t(key));
            }
        }
        parts.retain(|part| !part.is_empty());
        parts.join(", ")
    }

    fn draw(&self, ui: &Ui, rect: Rect, line: &Line) {
        let columns = Columns::of(rect);
        let painter = ui.painter();
        let is_scene = line.scene.is_some();
        let fill = if line.sounding && !is_scene {
            theme::ON_AIR
        } else if line.standby && !is_scene {
            if line.broken {
                theme::AMBER_BG
            } else {
                theme::STANDBY
            }
        } else if is_scene {
            theme::ACCENT_900
        } else if ui.rect_contains_pointer(rect) {
            theme::SURFACE
        } else {
            theme::PANEL
        };
        painter.rect_filled(rect, 0.0, fill);
        let hairline = Stroke::new(1.0, theme::NEUTRAL_900);
        painter.hline(rect.x_range(), rect.bottom() - 0.5, hairline);
        // Both at once: red, with a green edge.
        if line.sounding && line.standby && !is_scene {
            painter.rect_filled(rect.with_max_x(rect.left() + 6.0), 0.0, theme::STANDBY_TEXT);
        }
        let is_marked = self.is_marked(line.selected);
        if is_marked {
            let edge = rect.with_max_x(rect.left() + 3.0);
            painter.rect_filled(edge, 0.0, theme::ACCENT_300);
        }
        if is_marked || self.selected == Some(line.selected) {
            let stroke = Stroke::new(1.5, theme::ACCENT_300);
            painter.rect_stroke(rect, 0.0, stroke, StrokeKind::Inside);
        }

        let strong = is_scene || line.sounding || line.standby;
        let font = |size| {
            if strong {
                theme::semibold(size)
            } else {
                theme::font(size)
            }
        };
        let left = Align2::LEFT_CENTER;
        let indent = f32::from(line.depth.min(6)) * 10.0;
        let number = columns.number.with_min_x(columns.number.left() + indent);
        widgets::line(painter, number, left, &line.number, font(15.0), theme::TEXT);
        let sign = match line.scene {
            Some(Some(_)) => icon::CARET_RIGHT,
            Some(None) => icon::CARET_DOWN,
            None if line.off => icon::PROHIBIT,
            None if line.broken => icon::WARNING,
            None if line.standby => icon::ARROW_FAT_RIGHT,
            None if line.paused => icon::PAUSE,
            None if line.sounding => icon::SPEAKER_HIGH,
            None if line.asked => icon::HOURGLASS,
            None if line.shown => icon::PROJECTOR_SCREEN,
            // Where there is no column for the kind.
            None if rect.width() < NARROW && !is_scene => fold_sign(line).unwrap_or(line.sign),
            None => "",
        };
        // It keeps its place, but it does not count.
        let plain_text = match line.off && !line.sounding {
            true => theme::NEUTRAL_500,
            false => theme::TEXT,
        };
        let colour = if line.off {
            plain_text
        } else if line.broken {
            theme::AMBER
        } else {
            theme::TEXT
        };
        let center = Align2::CENTER_CENTER;
        widgets::line(
            painter,
            columns.sign,
            center,
            sign,
            theme::font(17.0),
            colour,
        );

        let mut name = columns.name.with_min_x(columns.name.left() + indent);
        // A line at the left joins what a group holds.
        for _ in 0..line.inside.0.min(4) {
            let edge = Rect::from_min_size(
                pos2(name.left() + 3.0, rect.top()),
                vec2(3.0, rect.height()),
            );
            painter.rect_filled(edge, 0.0, theme::ACCENT);
            name.min.x += INSIDE;
        }
        if !is_scene {
            if let Some(colour) = line.colour {
                let at = pos2(name.left() + 5.0, rect.center().y);
                painter.rect_filled(Rect::from_center_size(at, vec2(9.0, 9.0)), 0.0, colour);
            }
            name.min.x += 18.0;
        }
        let is_narrow = rect.width() < NARROW;
        // Where there are no columns, what runs is beside the time.
        let mut running = line.clocks.running().filter(|_| is_narrow);
        let (first, second) = (running.next(), running.next());
        if let Some(second) = second {
            let place = columns
                .time
                .translate(vec2(-columns.time.width() - 14.0, 0.0));
            second.draw_left(ui, place);
            name.max.x = place.left() - 10.0;
        }
        let mut signs = match &line.chain {
            Some(chain) if is_narrow => chain.whole.clone(),
            Some(chain) => chain.rest.clone(),
            None => String::new(),
        };
        // On what it acts is seen also where its column is not.
        if line.leads.is_some() && rect.width() < ROOMY {
            signs = format!("{} {signs}", line.target.0).trim_end().to_owned();
        }
        if !signs.is_empty() {
            let right = Align2::RIGHT_CENTER;
            let place = name.with_min_x(name.right() - 150.0_f32.min(name.width() / 2.0));
            let colour = if line.sounding || line.standby {
                theme::TEXT
            } else {
                theme::NEUTRAL_400
            };
            let width = widgets::line(painter, place, right, &signs, font(14.0), colour);
            name.max.x -= width + 10.0;
        }
        // The name is cut only as much as the sign of the notes needs.
        let whole = name;
        if !line.notes.is_empty() {
            name.max.x -= NOTE;
        }
        let width = widgets::line(painter, name, left, &line.name, font(15.0), plain_text);
        if !line.notes.is_empty() {
            let colour = if line.sounding || line.standby {
                theme::TEXT
            } else {
                theme::NEUTRAL_400
            };
            let notes = whole.with_min_x(whole.left() + width + 14.0);
            if notes.width() < NOTES {
                let sign = whole.with_min_x(name.max.x);
                let right = Align2::RIGHT_CENTER;
                widgets::line(painter, sign, right, icon::NOTE, theme::font(14.0), colour);
            } else {
                let small = theme::font(13.0);
                widgets::line(painter, notes, left, &line.notes, small, colour);
            }
        }
        if let Some(Some(folded)) = line.scene.or(line.group) {
            name.min.x += width + 14.0;
            self.draw_folded(ui, name, folded);
        }
        if let Some(first) = first {
            first.draw_left(ui, columns.time);
            return;
        }
        if is_narrow {
            let right = Align2::RIGHT_CENTER;
            let font = font(15.0);
            widgets::line(painter, columns.time, right, &line.time, font, plain_text);
            return;
        }
        if !is_scene {
            let quiet = if strong {
                plain_text
            } else {
                theme::NEUTRAL_400
            };
            let place = columns.kind;
            let font = theme::font(16.0);
            let sign = fold_sign(line).unwrap_or(line.sign);
            widgets::line(painter, place, center, sign, font, quiet);
        }
        let (clocks, is_wide) = (&line.clocks, rect.width() >= ROOMY);
        for (cell, place) in [
            (&clocks.before, columns.before),
            (&clocks.lasts, columns.time),
            (&clocks.after, columns.after),
        ] {
            cell.draw(ui, place, is_wide, strong, plain_text);
        }
        if columns.target.width() < 12.0 {
            return;
        }
        let (target, missing) = &line.target;
        let colour = if *missing {
            theme::AMBER_TEXT
        } else {
            plain_text
        };
        widgets::line(painter, columns.target, left, target, font(15.0), colour);
    }

    /// What a folded scene hides, in its title (U7).
    fn draw_folded(&self, ui: &Ui, mut rect: Rect, folded: Folded) {
        let left = Align2::LEFT_CENTER;
        let mut put = |text: &str, colour| {
            let width = widgets::line(ui.painter(), rect, left, text, theme::font(14.0), colour);
            rect.min.x += width + 14.0;
        };
        put(&self.tr.tn("scene-cues", folded.cues), theme::NEUTRAL_400);
        if folded.sounding {
            let text = format!("{} {}", icon::SPEAKER_HIGH, self.tr.t("row-sounding"));
            put(&text, theme::ON_AIR_TEXT);
        }
        if folded.standby {
            let text = format!("{} {}", icon::ARROW_FAT_RIGHT, self.tr.t("row-standby"));
            put(&text, theme::STANDBY_LIGHT);
        }
    }

    fn attend(
        &mut self,
        ui: &Ui,
        rect: Rect,
        response: &egui::Response,
        line: &Line,
        asked: &mut Vec<MenuItem>,
    ) {
        let spoken = self.spoken(line);
        let chosen = self.selected == Some(line.selected) || self.is_marked(line.selected);
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Row, true, chosen, &spoken));
        let is_on_kind = response
            .hover_pos()
            .is_some_and(|at| Columns::of(rect).kind.contains(at));
        if is_on_kind && !line.kind.is_empty() {
            response.clone().on_hover_text(&line.kind);
        }
        let on_sign = Columns::of(rect).sign.expand2(vec2(6.0, 0.0));
        let pointer = response.interact_pointer_pos();
        let at_sign = pointer.is_some_and(|at| on_sign.contains(at));
        if response.drag_started() && !self.view.is_locked() {
            self.dragging = Some(line.selected);
        }
        let modifiers = ui.input(|i| i.modifiers);
        let adds = modifiers.command || self.marked.adding;
        if response.clicked() && modifiers.shift {
            self.mark_until(ui, line.selected);
        } else if response.clicked()
            && adds
            && let Selected::Cue(cue) = line.selected
        {
            self.mark(ui, cue);
        } else if let Selected::Scene(scene) = line.selected
            && ((response.clicked() && at_sign) || (response.double_clicked() && !at_sign))
        {
            if !self.folded.remove(&scene) {
                self.folded.insert(scene);
            }
        } else if response.clicked()
            && line.group.is_some()
            && pointer.is_some_and(|at| fold_place(rect).contains(at))
            && let Selected::Cue(group) = line.selected
        {
            self.turn_fold(group);
        } else if response.double_clicked()
            && let Selected::Cue(cue) = line.selected
        {
            self.command(Command::Standby(cue));
        } else if response.clicked() && !adds {
            let target = Columns::of(rect).target;
            let on_target = pointer.is_some_and(|at| target.contains(at));
            let leads = line.leads.filter(|_| on_target);
            let leads = leads.filter(|cue| self.view.show.cue(*cue).is_some());
            if let Some(cue) = leads {
                self.bring(ui, Selected::Cue(cue));
                return;
            }
            self.select(ui, line.selected);
        }
        Popup::context_menu(response).show(|ui| self.row_menu(ui, line, asked));
    }

    fn turn_fold(&mut self, group: CueId) {
        if !self.folded_groups.remove(&group) {
            self.folded_groups.insert(group);
        }
    }

    /// Plays the cue that is selected, or stops it (U12). It is with its
    /// details, and not in each row, where a press by mistake is a sound.
    pub(super) fn play_button(&mut self, ui: &mut Ui, id: CueId) {
        let Some(cue) = self.view.show.cue(id) else {
            return;
        };
        let (sounds, asked) = (
            match cue.kind {
                CueKind::Group(_) => self.view.goes(id),
                _ => self.view.voice(id).is_some(),
            },
            self.view.state.asked == Some(id),
        );
        let (sign, says) = if sounds {
            (icon::STOP, "row-stop")
        } else if asked {
            (icon::HOURGLASS, "row-loading")
        } else if self.can_play(cue) {
            (icon::PLAY, "row-play")
        } else {
            return;
        };
        let says = self.tr.ta(says, &[("cue", &full_name(cue))]);
        let response = if sounds {
            let voice = self.view.voice(id);
            let cuts = voice.is_some_and(|voice| voice.stopping || voice.paused);
            let left = voice.and_then(|voice| voice.stop_left);
            let sign = Sign::of_stop(self.view.config.stop.fade_ms, cuts);
            let response = sign.button(ui, "");
            widgets::sweep(ui.painter(), response.rect, left, theme::AMBER_TEXT);
            response
        } else {
            ui.button(sign)
        };
        let response = response.on_hover_text(&says);
        super::controls::named(&response, &says);
        let now = ui.input(|i| i.time);
        if sounds || asked {
            // The second click of two on play is not for the stop that took
            // its place.
            let two_clicks = ui.ctx().options(|o| o.input_options.max_double_click_delay);
            let interval = f64::from(self.view.config.go.min_interval_ms) / 1000.0;
            let hurried = self
                .played
                .is_some_and(|(played, at)| played == id && now - at < interval.max(two_clicks));
            if self.used(ui, &response) && !hurried {
                self.command(Command::StopCue(id));
            }
        } else if response.clicked() {
            self.play(id, now);
        }
    }

    fn can_play(&self, cue: &Cue) -> bool {
        // Alone, neither of them does anything.
        let jumps = matches!(cue.kind, CueKind::GoTo(_) | CueKind::Wait(_));
        self.view.rehearses() && self.view.broken(cue.id).is_none() && !cue.off && !jumps
    }

    fn play(&mut self, cue: CueId, now: f64) {
        self.played = Some((cue, now));
        self.command(Command::Play(cue));
    }

    /// All that can be done with a row, for the button that opens it on a
    /// phone (U18).
    pub(super) fn more_menu(&mut self, ui: &mut Ui, selected: Selected) {
        let show = self.view.show.clone();
        let line = match selected {
            Selected::Cue(id) => show.cue(id).map(|cue| {
                let mut line = self.cue_line(cue, 0, (0, None));
                let is_folded = self.folded_groups.contains(&id);
                let is_group = matches!(cue.kind, CueKind::Group(_));
                line.group = is_group.then(|| is_folded.then(Folded::default));
                line
            }),
            Selected::Scene(id) => show.scene(id).map(|scene| scene_line(scene, None)),
        };
        let mut asked = Vec::new();
        if let Some(line) = line {
            self.row_menu(ui, &line, &mut asked);
        }
        for asked in asked {
            self.attend_menu(ui, asked);
        }
    }

    fn row_menu(&self, ui: &mut Ui, line: &Line, asked: &mut Vec<MenuItem>) {
        let mut item = |key: &str, what: MenuItem| {
            if ui.button(self.tr.t(key)).clicked() {
                asked.push(what);
            }
        };
        if let Selected::Cue(cue) = line.selected
            && !line.off
            && self
                .view
                .show
                .cue(cue)
                .is_some_and(|cue| !matches!(cue.kind, CueKind::GoTo(_)))
        {
            item("cue-to-standby", MenuItem::Standby(cue));
            let plays = self.view.show.cue(cue).is_some_and(|c| self.can_play(c));
            if plays && !line.sounding && !line.asked {
                item("part-play", MenuItem::Play(cue));
            }
        }
        if let (Selected::Cue(cue), Some(folded)) = (line.selected, line.group) {
            let says = match folded {
                Some(_) => "group-unfold",
                None => "group-fold",
            };
            item(says, MenuItem::Fold(cue));
        }
        if let Selected::Cue(cue) = line.selected
            && let Some(voice) = self.view.voice(cue).filter(|voice| !voice.stopping)
        {
            item("voice-stop", MenuItem::Stop(cue));
            match voice.repeats {
                true => item("voice-repeat-off", MenuItem::Repeat(cue, false)),
                false => item("voice-repeat", MenuItem::Repeat(cue, true)),
            }
        }
        if self.view.is_locked() {
            widgets::note(ui, &self.tr.t("locked"));
            return;
        }
        if let Some(cues) = self.several().filter(|_| self.is_marked(line.selected)) {
            widgets::note(ui, &self.tr.tn("scene-cues", cues.len()));
            let mut item = |key: &str, what: ToAll| {
                if ui.button(self.tr.t(key)).clicked() {
                    asked.push(MenuItem::All(what));
                }
            };
            item("group-make", ToAll::Gather);
            item("cue-duplicate", ToAll::Duplicate);
            item("cue-turn-off", ToAll::Turn(true));
            item("cue-turn-on", ToAll::Turn(false));
            item("move-up", ToAll::Move(true));
            item("move-down", ToAll::Move(false));
            item("cue-remove", ToAll::Remove);
            return;
        }
        let mut item = |key: &str, what: MenuItem| {
            if matches!(what, MenuItem::Line) {
                ui.separator();
            } else if ui.button(self.tr.t(key)).clicked() {
                asked.push(what);
            }
        };
        match line.selected {
            Selected::Cue(cue) => {
                let kind = self.view.show.cue(cue).map(|cue| &cue.kind);
                let is_audio = matches!(kind, Some(CueKind::Audio(_)));
                let is_group = matches!(kind, Some(CueKind::Group(_)));
                // Its file is in the other computer.
                if is_audio && self.view.controls.is_none() {
                    item("part-open", MenuItem::Configure(cue));
                }
                let own = self.view.show.cue(cue);
                item("", MenuItem::Line);
                if own.is_some_and(|cue| self.is_heard(cue)) {
                    item("add-fade-below", MenuItem::Add(cue, Below::Fade));
                }
                if own.is_some_and(|cue| self.is_heard(cue) || cue.is_seen()) {
                    item("add-stop-below", MenuItem::Add(cue, Below::Stop));
                }
                if self.has_loop(cue) {
                    item("add-leave-below", MenuItem::Add(cue, Below::Leave));
                }
                item("add-wait-below", MenuItem::Add(cue, Below::Wait));
                item("", MenuItem::Line);
                item("cue-mark", MenuItem::Mark(cue));
                item("cue-duplicate", MenuItem::Duplicate(cue));
                let turn = if line.off {
                    "cue-turn-on"
                } else {
                    "cue-turn-off"
                };
                item(turn, MenuItem::Turn(cue));
                item("settings-copy", MenuItem::Copy(cue));
                item("move-up", MenuItem::Move(line.selected, true));
                item("move-down", MenuItem::Move(line.selected, false));
                if !self.view.show.elsewhere(cue).is_empty() {
                    item("group-bring", MenuItem::Bring(cue));
                }
                if own.is_some_and(|cue| !matches!(cue.kind, CueKind::GoTo(_))) {
                    item("group-make", MenuItem::Gather(cue));
                }
                if self.view.show.holder(cue).is_some() {
                    item("group-out", MenuItem::TakeOut(cue));
                }
                if is_group {
                    item("group-undo", MenuItem::Remove(line.selected, false));
                    item("group-remove-all", MenuItem::Remove(line.selected, true));
                } else {
                    item("cue-remove", MenuItem::Remove(line.selected, false));
                }
                if let Some(now) = own.map(|cue| cue.colour)
                    && let Some(colour) = self.colours(ui, Some(now))
                {
                    asked.push(MenuItem::Colour(cue, colour));
                    ui.close();
                }
            }
            Selected::Scene(_) => {
                item("scene-renumber", MenuItem::Renumber(line.selected));
                item("move-up", MenuItem::Move(line.selected, true));
                item("move-down", MenuItem::Move(line.selected, false));
                item("scene-remove", MenuItem::Remove(line.selected, false));
                item("scene-remove-all", MenuItem::Remove(line.selected, true));
            }
        }
    }

    fn attend_menu(&mut self, ui: &Ui, item: MenuItem) {
        match item {
            MenuItem::Mark(cue) => self.start_marking(ui, cue),
            MenuItem::All(what) => {
                if let Some(cues) = self.several() {
                    self.do_to_all(cues, what);
                }
            }
            MenuItem::Line => {}
            MenuItem::Add(cue, what) => self.add_below(ui, cue, what),
            MenuItem::Stop(cue) => self.command(Command::StopCue(cue)),
            MenuItem::Repeat(cue, on) => self.command(Command::Repeat { cue, on }),
            MenuItem::Colour(cue, colour) => self.change_cue(cue, |cue| cue.colour = colour),
            MenuItem::Standby(cue) => self.command(Command::Standby(cue)),
            MenuItem::Duplicate(cue) => self.duplicate(cue),
            MenuItem::Turn(cue) => self.change_cue(cue, |cue| cue.off = !cue.off),
            MenuItem::Copy(cue) => self.copy_settings(cue),
            MenuItem::Move(selected, up) => self.move_by_one(selected, up),
            MenuItem::Renumber(Selected::Scene(scene)) => self.edit(Edit::Renumber(Some(scene))),
            MenuItem::Renumber(Selected::Cue(_)) => {}
            MenuItem::Play(cue) => {
                let now = self.now;
                self.play(cue, now);
            }
            MenuItem::Configure(cue) => {
                self.select(ui, Selected::Cue(cue));
                self.open_part(cue);
            }
            MenuItem::Fold(group) => self.turn_fold(group),
            MenuItem::Gather(cue) => self.gather(vec![cue]),
            MenuItem::Bring(group) => {
                let cues = self.view.show.to_bring(group);
                self.edit(Edit::PutInto { group, cues });
            }
            MenuItem::TakeOut(cue) => self.edit(Edit::TakeOut(vec![cue])),
            MenuItem::Remove(Selected::Cue(cue), true) => {
                let all = self.view.show.with_blocks(&[cue]);
                self.edit(Edit::RemoveCues(all));
            }
            MenuItem::Remove(Selected::Cue(cue), false) => self.remove_cue(cue),
            MenuItem::Remove(Selected::Scene(scene), all) => self.remove_scene(scene, all),
        }
    }

    /// The rows of what moves: the first one, and the first that is not of it.
    fn block(&self, selected: Selected) -> Option<(usize, usize)> {
        let show = &self.view.show;
        match selected {
            Selected::Cue(cue) => show.cue_row(cue).zip(show.cue_end(cue)),
            Selected::Scene(scene) => show.scene_rows(scene),
        }
    }

    /// Moves a row to be before the one that is now in `before`.
    fn move_before(&mut self, selected: Selected, before: usize) {
        let Some((start, end)) = self.block(selected) else {
            return;
        };
        let to = if before >= end {
            before - (end - start)
        } else if before < start {
            before
        } else {
            return;
        };
        if to == start {
            return;
        }
        self.reveal = Some(selected);
        self.edit(match selected {
            Selected::Cue(cue) => Edit::MoveCue { cue, to },
            Selected::Scene(scene) => Edit::MoveScene { scene, to },
        });
    }

    pub(super) fn move_by_one(&mut self, selected: Selected, up: bool) {
        let Some((start, end)) = self.block(selected) else {
            return;
        };
        let before = match selected {
            Selected::Cue(cue) => self.beside_cue(cue, start, end, up),
            // Past a whole scene of its level.
            Selected::Scene(scene) => self.beside(scene, start, end, up),
        };
        let total = self.view.show.rows().count();
        if let Some(before) = before.filter(|before| *before <= total) {
            self.move_before(selected, before);
        }
    }

    /// A cue goes in and out of the groups on its way. A group goes past the
    /// others whole.
    fn beside_cue(&self, cue: CueId, start: usize, end: usize, up: bool) -> Option<usize> {
        let show = &self.view.show;
        let is_group = |id: CueId| matches!(show.cue(id).map(|c| &c.kind), Some(CueKind::Group(_)));
        let next = if up { start.checked_sub(1)? } else { end };
        if !is_group(cue) {
            return Some(if up { next } else { next + 1 });
        }
        let own = show.holder(cue);
        let Some(Row::Cue(other)) = show.rows().nth(next) else {
            return Some(if up { next } else { next + 1 });
        };
        let mut other = other.id;
        while let Some(holder) = show.holder(other).filter(|holder| Some(*holder) != own) {
            // The next one is out of the group that holds this one.
            if Some(holder) == Some(cue) || !up {
                break;
            }
            other = holder;
        }
        if up {
            show.cue_row(other)
        } else {
            show.cue_end(other)
        }
    }

    fn beside(
        &self,
        scene: fl_model::SceneId,
        start: usize,
        end: usize,
        up: bool,
    ) -> Option<usize> {
        let show = &self.view.show;
        let depth = show.scene(scene)?.depth;
        let is_beside = |row: &Row<'_>| matches!(row, Row::Scene(s) if s.depth <= depth);
        let rows: Vec<Row<'_>> = show.rows().collect();
        if up {
            rows.get(..start)?.iter().rposition(is_beside)
        } else {
            let next = rows.get(end)?;
            let Row::Scene(next) = next else { return None };
            // The end of the one below, or what is after the one that holds it.
            Some(match next.depth == depth {
                true => show.scene_rows(next.id)?.1,
                false => end + 1,
            })
        }
    }

    /// Follows a row that is being dragged, and says where it will go.
    fn drag(&mut self, ui: &Ui, seen: Rect, first: usize, ends: &[usize], total: usize) {
        let Some(moved) = self.dragging else { return };
        let (at, released) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.any_released()));
        if let Some(at) = at.filter(|at| ui.clip_rect().contains(*at)) {
            let height = self.row_height();
            let below = ((at.y - seen.top()) / height).round().max(0.0) as usize;
            let row = (first + below).min(ends.len());
            let y = seen.top() + (row - first.min(row)) as f32 * height;
            let stroke = Stroke::new(3.0, theme::ACCENT_300);
            ui.painter().hline(seen.x_range(), y, stroke);
            if released {
                let before = ends.get(row).copied().unwrap_or(total);
                match self.several().filter(|_| self.is_marked(moved)) {
                    Some(cues) => self.move_all_before(cues, before),
                    None => self.move_before(moved, before),
                }
            }
        }
        if released || at.is_none() {
            self.dragging = None;
        }
    }

    pub(super) fn add_menu(&mut self, ui: &mut Ui) {
        self.add_kinds(ui, Place::List);
        ui.separator();
        if ui.button(self.tr.t("add-scene")).clicked() {
            self.add_scene(false);
        }
        if ui.button(self.tr.t("add-scene-inside")).clicked() {
            self.add_scene(true);
        }
    }

    fn add_fade(&mut self, target: CueId, place: Place) {
        let name = self.acting_name("fade-named", target);
        let fade = FadeCue {
            target,
            level: Some(Level::OFF),
            sends: Vec::new(),
            duration_ms: 3000,
            curve: fl_model::Curve::EqualPower,
            stop_target: true,
        };
        self.add_cue(&name, CueKind::Fade(fade), place);
    }

    fn add_stop(&mut self, target: StopTarget, place: Place) {
        let name = self.stop_name(target);
        let fade_ms = self.view.config.stop.fade_ms;
        self.add_cue(&name, CueKind::Stop(StopCue { target, fade_ms }), place);
    }

    fn add_leave(&mut self, target: CueId, place: Place) {
        let name = self.acting_name("leave-named", target);
        self.add_cue(&name, CueKind::Leave(LeaveCue { target }), place);
    }

    fn add_wait(&mut self, place: Place) {
        let name = self.tr.t("wait-named");
        let duration_ms = 5000;
        self.add_cue(&name, CueKind::Wait(WaitCue { duration_ms }), place);
    }

    /// What acts on a cue goes right under it (U52).
    fn add_below(&mut self, ui: &Ui, cue: CueId, what: Below) {
        self.select(ui, Selected::Cue(cue));
        match what {
            Below::Fade => self.add_fade(cue, Place::List),
            Below::Stop => self.add_stop(StopTarget::Cue(cue), Place::List),
            Below::Leave => self.add_leave(cue, Place::List),
            Below::Wait => self.add_wait(Place::List),
        }
    }

    /// The kinds of cue, to add one.
    pub(super) fn add_kinds(&mut self, ui: &mut Ui, place: Place) {
        if ui.button(self.tr.t("add-audio")).clicked() {
            self.ask(Request::PickAudio(place));
        }
        // A phone projects nothing.
        if !self.touch && ui.button(self.tr.t("add-seen")).clicked() {
            self.ask(Request::PickSeen(place));
        }
        // A fade acts on another cue, so there must be one.
        let target = self.default_target();
        let fade = ui.add_enabled(target.is_some(), egui::Button::new(self.tr.t("add-fade")));
        if fade.clicked()
            && let Some(target) = target
        {
            self.add_fade(target, place);
        }
        if ui.button(self.tr.t("add-stop")).clicked() {
            // The one that is selected, as a fade. Without one, everything.
            let target = self.selected_target(true);
            self.add_stop(target.map_or(StopTarget::All, StopTarget::Cue), place);
        }
        let target = self.loop_target().or(target);
        let leave = ui.add_enabled(target.is_some(), egui::Button::new(self.tr.t("add-leave")));
        if leave.clicked()
            && let Some(target) = target
        {
            self.add_leave(target, place);
        }
        // Nothing follows a cue of the panel, so a wait is of no use there.
        if place == Place::List && ui.button(self.tr.t("add-wait")).clicked() {
            self.add_wait(place);
        }
        // Nor does the standby go to the panel.
        let first = self.jump_target();
        let jump = egui::Button::new(self.tr.t("add-go-to"));
        if place == Place::List
            && ui.add_enabled(first.is_some(), jump).clicked()
            && let Some(target) = first
        {
            let name = self.jump_name(target);
            self.add_cue(&name, CueKind::GoTo(GoToCue { target }), place);
        }
        if !self.touch && ui.button(self.tr.t("add-black")).clicked() {
            let name = self.tr.t("black-named");
            self.add_cue(&name, CueKind::Still(StillCue::default()), place);
        }
        if !self.touch && ui.button(self.tr.t("add-text")).clicked() {
            let name = self.tr.t("text-named");
            let still = StillCue {
                text: Some(ScreenText::default()),
                ..StillCue::default()
            };
            self.add_cue(&name, CueKind::Still(still), place);
        }
        self.add_message(ui, place);
        if ui.button(self.tr.t("add-group")).clicked() {
            // Those that are selected are what it is for.
            if place == Place::List
                && let Some(cues) = self.several()
            {
                self.gather(cues);
                return;
            }
            let name = self.tr.t("group-named");
            self.add_cue(&name, CueKind::Group(GroupCue::default()), place);
        }
    }

    /// Whether a fade, a stop or a loop exit can act on it: it sounds, or it is
    /// a group with something that does (R158).
    fn is_heard(&self, cue: &Cue) -> bool {
        let show = &self.view.show;
        let mut members = show.members(cue.id).into_iter();
        cue.file().is_some()
            || members.any(|(id, _)| show.cue(id).is_some_and(|cue| cue.file().is_some()))
    }

    /// The cue that is selected, of the list or of the panel, if it can be acted
    /// on. `seen`: also what is only seen.
    fn selected_target(&self, seen: bool) -> Option<CueId> {
        let Some(Selected::Cue(id)) = self.selected else {
            return None;
        };
        let cue = self.view.show.cue(id)?;
        (self.is_heard(cue) || (seen && cue.is_seen())).then_some(id)
    }

    /// The one that is selected, or the last one that sounds before the place
    /// where the new cue goes.
    fn default_target(&self) -> Option<CueId> {
        if let Some(cue) = self.selected_target(false) {
            return Some(cue);
        }
        let is_audio = |cue: &&std::sync::Arc<Cue>| cue.file().is_some();
        let found = self.before_place().iter().rev().find(is_audio);
        found
            .or_else(|| self.view.show.cues.iter().find(is_audio))
            .map(|cue| cue.id)
    }

    fn before_place(&self) -> &[std::sync::Arc<Cue>] {
        let cues = &self.view.show.cues;
        let until = match self.selected {
            Some(Selected::Cue(cue)) => self.view.show.position(cue).map(|at| at + 1),
            _ => None,
        };
        cues.get(..until.unwrap_or(cues.len())).unwrap_or_default()
    }

    /// The one that is selected if it goes round, or the last one that does
    /// before the place where the new cue goes.
    fn loop_target(&self) -> Option<CueId> {
        let selected = self.selected_target(false);
        if let Some(id) = selected.filter(|id| self.has_loop(*id)) {
            return Some(id);
        }
        let mut before = self.before_place().iter().rev();
        before
            .find(|cue| cue.file().is_some() && self.has_loop(cue.id))
            .map(|cue| cue.id)
    }

    /// Whether it, or something of it, goes round until it is left.
    pub(super) fn has_loop(&self, id: CueId) -> bool {
        let show = &self.view.show;
        let members = show.members(id).into_iter().map(|(cue, _)| cue);
        let mut all = std::iter::once(id)
            .chain(members)
            .filter_map(|id| show.cue(id));
        all.any(|cue| match &cue.kind {
            CueKind::Audio(audio) => !audio.part.loops.is_empty() || cue.then == Then::AtGo,
            _ => false,
        })
    }

    /// The name of what acts on a cue, which says on which.
    pub(super) fn acting_name(&self, key: &str, target: CueId) -> String {
        let cue = self.view.show.cue(target).map(name_of).unwrap_or_default();
        self.tr.ta(key, &[("cue", &cue)])
    }

    pub(super) fn stop_name(&self, target: StopTarget) -> String {
        match target {
            StopTarget::Cue(cue) => self.acting_name("voice-stop-cue", cue),
            StopTarget::All => self.tr.t("stop-named"),
        }
    }

    /// The first cue of the scene where a jump goes, which is what is most
    /// often repeated, or that of the list.
    fn jump_target(&self) -> Option<CueId> {
        let cues = &self.view.show.cues;
        let selected = match self.selected {
            Some(Selected::Cue(cue)) => self.view.show.position(cue),
            _ => None,
        };
        let until = selected.map_or(cues.len(), |at| at + 1);
        let start = self.view.show.scene_start(until);
        let own = cues.get(start..until).unwrap_or_default().iter();
        own.chain(cues)
            .find(|cue| !matches!(cue.kind, CueKind::GoTo(_)))
            .map(|cue| cue.id)
    }

    pub(super) fn jump_name(&self, target: CueId) -> String {
        let cue = self.view.show.cue(target).map(full_name);
        let cue = cue.unwrap_or_default();
        self.tr.ta("go-to-named", &[("cue", &cue)])
    }

    /// The cues of the list where a jump may lead.
    pub(super) fn landings(&self) -> Vec<(CueId, String)> {
        let cues = self.view.show.cues.iter();
        let real = cues.filter(|cue| !matches!(cue.kind, CueKind::GoTo(_)));
        real.map(|cue| (cue.id, full_name(cue))).collect()
    }

    /// What can be acted on, to choose one. `seen`: also what is only seen.
    pub(super) fn targets(&self, seen: bool) -> Vec<(CueId, String)> {
        let all = self.view.show.all_cues();
        let some = all.filter(|cue| self.is_heard(cue) || (seen && cue.is_seen()));
        some.map(|cue| (cue.id, full_name(cue))).collect()
    }
}

/// What is added under a cue, from its menu.
#[derive(Debug, Clone, Copy)]
enum Below {
    Fade,
    Stop,
    Leave,
    Wait,
}

/// What was chosen in the menu of a row.
#[derive(Debug, Clone, Copy)]
enum MenuItem {
    /// Between two parts of the menu.
    Line,
    Add(CueId, Below),
    Stop(CueId),
    Repeat(CueId, bool),
    Colour(CueId, Option<Colour>),
    /// The first of several.
    Mark(CueId),
    /// To those that are selected.
    All(ToAll),
    Standby(CueId),
    /// In rehearsal.
    Play(CueId),
    /// In its window.
    Configure(CueId),
    /// In a new group.
    Gather(CueId),
    /// It folds a group, or unfolds it.
    Fold(CueId),
    /// Those of a group that are elsewhere (R161).
    Bring(CueId),
    /// Of its group.
    TakeOut(CueId),
    Duplicate(CueId),
    /// On or off.
    Turn(CueId),
    /// Its settings, for others.
    Copy(CueId),
    /// `true`: up.
    Move(Selected, bool),
    Renumber(Selected),
    /// `true`: with all that a scene or a group holds.
    Remove(Selected, bool),
}

/// The arrow of a group with cues under it.
fn fold_sign(line: &Line) -> Option<&'static str> {
    line.group.map(|folded| match folded {
        Some(_) => icon::CARET_RIGHT,
        None => icon::CARET_DOWN,
    })
}

/// Where that arrow is.
fn fold_place(row: Rect) -> Rect {
    let columns = Columns::of(row);
    let place = match row.width() < NARROW {
        true => columns.sign,
        false => columns.kind,
    };
    place.expand2(vec2(3.0, 0.0))
}

fn scene_line(scene: &Scene, folded: Option<Folded>) -> Line {
    let hides = folded.unwrap_or_default();
    Line {
        selected: Selected::Scene(scene.id),
        depth: scene.depth,
        inside: (0, None),
        number: scene.number.clone(),
        name: scene.name.clone(),
        kind: String::new(),
        time: String::new(),
        target: (String::new(), false),
        colour: None,
        standby: hides.standby,
        sounding: hides.sounding,
        shown: false,
        paused: false,
        broken: false,
        asked: false,
        off: false,
        leads: None,
        chain: None,
        clocks: Clocks::default(),
        sign: "",
        notes: String::new(),
        scene: Some(folded),
        group: None,
    }
}

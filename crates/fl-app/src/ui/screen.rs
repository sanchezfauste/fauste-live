//! The screen: its parts, and what the operator asks for with them.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Instant;

use egui::{Frame, Margin, Panel, Stroke};
use fl_engine::director::EngineNotice;
use fl_link::{LinkNotice, ToEngine, ToInterface};
use fl_model::{
    Command, Config, ControlAction, Cue, CueId, CueKind, Edit, Message, MidiMessage, NewCue,
    NewScene, Notice, OutputId, Patch, Row, SceneId, ScreenRef, StillCue, Then, VoiceId,
};

use crate::shapes::{Measure, Wanted};

use super::compact::Size;
use super::i18n::I18n;
use super::keys::Action;
use super::media::kind_of;
use super::panel::Middle;
use super::theme;
use super::view::{Link, View, name_of};
use super::widgets;

/// What the screen cannot do by itself.
#[derive(Debug, Clone, PartialEq)]
pub enum Request {
    Engine(ToEngine),
    /// Asks for audio files, to be added.
    PickAudio(Place),
    /// Asks for pictures and videos, to be added.
    PickSeen(Place),
    /// Asks for another file for a cue.
    PickFileFor(CueId),
    /// The files whose shape is wanted (R71).
    Analyse(Wanted),
    /// Measures how loud these cues are, one by one (R74).
    Measure(Vec<Measure>),
    StopMeasuring,
    /// Reads files to their end, one by one, to see that they are whole.
    ReadWhole(Vec<PathBuf>),
    StopReading,
    /// Files or folders that were dropped.
    Add(Vec<PathBuf>, Place),
    /// With a dialog, or with the page of the shows.
    OpenShow,
    /// Copies into the application a show with its media (N6).
    BringShow,
    DeleteShow(PathBuf),
    SaveShowAs,
    /// Asks where to save the cue list, and shows it (R137).
    SaveSheet {
        text: String,
        extension: &'static str,
    },
    /// Asks for a folder, to save the show there with its media.
    SavePortable,
    StopCopying,
    /// Opens the folder of the reports, with the file manager.
    OpenReports,
    /// Opens the notices of the libraries, with the browser.
    OpenNotices(PathBuf),
    /// Controls another computer: its address, and its code as it was typed
    /// (R70).
    Control(String, String),
    /// Goes back to the show of this device.
    PlayHere,
    /// Tries to start the engine again.
    Retry,
    /// Closes the window, which asks if something sounds (P5).
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Selected {
    Cue(CueId),
    Scene(SceneId),
}

/// Where a new cue goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    List,
    Panel,
}

/// A screen of this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Monitor {
    pub screen: ScreenRef,
    /// The window of the show is there.
    pub is_own: bool,
}

/// What waits for its new key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Capturing {
    Show(Action),
    Button(CueId),
    /// A message of a controller (R62). The keys do what they always do.
    Control(ControlAction),
}

/// The engine stops waiting for a message a little later than this, so that
/// How long the place of a drop is waited for.
const DROP_SECS: f64 = 0.5;
/// no press meant to be learnt ever fires.
const LEARN_SECS: f64 = 25.0;

/// What is under the controls and the notices, which are always there (U3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    List,
    /// The part of its file that a cue plays.
    Part(CueId),
    Outputs,
    /// The strips of the outputs (U57).
    Mixer,
    Settings,
    /// What would not work (R52).
    Check,
    /// The copy of the show with its media.
    Portable,
    /// Those of a device that keeps them itself (N5).
    Shows,
    /// Choosing the computer to control.
    Remote,
    About,
    /// Closing while something sounds (P5).
    Closing,
}

/// A text that can be edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Field {
    ShowName,
    CueNumber(CueId),
    CueName(CueId),
    CueNotes(CueId),
    ScreenText(CueId),
    SceneNumber(SceneId),
    SceneName(SceneId),
    OutputName(OutputId),
    /// The page of the panel that is seen.
    Page,
    MessageAddress(CueId),
    MessageArguments(CueId),
    MessageBytes(CueId),
    /// By their places.
    DestinationName(usize),
    DestinationHost(usize),
}

/// What is being typed. It goes to the show when the field is left.
struct Draft {
    field: Field,
    text: String,
    /// What the show had when it started.
    was: String,
    /// Whether its field still has the focus.
    alive: bool,
}

pub struct Screen {
    pub view: View,
    /// The notices of the libraries, which come with the packages.
    pub library_notices: Option<PathBuf>,
    pub(super) tr: I18n,
    requests: Vec<Request>,
    pub(super) page: Page,
    pub(super) selected: Option<Selected>,
    pub(super) marked: super::several::Marked,
    /// When the details open. The list keeps its width until then, so that
    /// the second of two clicks finds the same row.
    opens: f64,
    pub(super) folded: HashSet<SceneId>,
    pub(super) folded_groups: HashSet<CueId>,
    draft: Option<Draft>,
    /// Whether a text field had the focus in the last frame.
    pub(super) typing: bool,
    pub(super) capturing: Option<Capturing>,
    /// Since when the engine waits for a message to learn.
    learning: Option<f64>,
    /// Whether the panel was opened or closed by hand.
    pub(super) panel: Option<bool>,
    pub(super) pages: super::pages::Pages,
    /// Its width while its border is dragged.
    pub(super) panel_width: Option<f32>,
    /// What sounds is in a column of its own (U55).
    pub(super) has_column: bool,
    /// Where the panel and the list were drawn, if they were.
    pub(super) panel_seen: Option<egui::Rect>,
    pub(super) rows_seen: Option<egui::Rect>,
    /// Files that were dropped, and when: where is not known yet.
    dropped: Option<(Vec<PathBuf>, f64)>,
    pub(super) dragging: Option<Selected>,
    /// A row to be brought into view.
    pub(super) reveal: Option<Selected>,
    /// Where the list is, and how much of it is seen.
    pub(super) list_seen: (f32, f32),
    standby: Option<CueId>,
    /// The next row that appears was added here, and is selected.
    pub(super) adding: bool,
    /// The level shown of each output, which falls slowly.
    pub(super) meters: HashMap<OutputId, super::meters::Levels>,
    pub(super) voice_meters: HashMap<VoiceId, Vec<f32>>,
    /// The last cue that was played from its row, and when.
    pub(super) played: Option<(CueId, f64)>,
    pub(super) shape: super::part::Seen,
    pub(super) shapes: super::shape::Shown,
    pub(super) proposing: super::propose::Proposing,
    pub(super) copied: super::settings_of::Copied,
    pub(super) find: Option<super::find::Find>,
    pub(super) copying: Option<super::portable::Copying>,
    pub(super) reading: Option<super::check::Reading>,
    /// Whether the notice of what would fail was closed, since the last
    /// change to Show.
    pub(super) check_closed: bool,
    /// That the key of the pause is of a button was read.
    pub(super) pause_key_closed: bool,
    /// Fingers, not a mouse: the rows are taller and a drag scrolls (U19).
    pub touch: bool,
    /// Those of this computer, to choose where the pictures are seen (U33).
    pub monitors: Vec<Monitor>,
    /// The application keeps the shows itself (N5): there is no other place
    /// to save them.
    pub keeps_shows: bool,
    pub(super) shows: super::shows::Shelf,
    pub(super) other: super::remote::Other,
    pub(super) size: Size,
    /// Where the list and the pages were in the last frame.
    pub(super) middle_seen: egui::Rect,
    /// What is seen of how a cue is configured (U42).
    pub(super) tab: super::part::Tab,
    /// Of the window of the settings.
    pub(super) section: super::settings::Section,
    /// Whether the details take the place of the list, on a small screen.
    pub(super) details: bool,
    /// The time of the window library, in seconds.
    pub(super) now: f64,
}

/// The frame of a part with no box of its own.
/// The width of the details of what is selected.
pub(super) const DETAILS: f32 = 352.0;

pub(super) fn plain(x: i8, y: i8) -> Frame {
    Frame::new()
        .fill(theme::BG)
        .inner_margin(Margin::symmetric(x, y))
}

impl Default for Screen {
    fn default() -> Self {
        Self::new()
    }
}

impl Screen {
    pub fn new() -> Self {
        Self {
            view: View::default(),
            library_notices: None,
            tr: I18n::new(""),
            requests: Vec::new(),
            page: Page::List,
            selected: None,
            marked: super::several::Marked::default(),
            opens: 0.0,
            folded: HashSet::new(),
            folded_groups: HashSet::new(),
            draft: None,
            typing: false,
            capturing: None,
            learning: None,
            panel: None,
            pages: super::pages::Pages::default(),
            panel_width: None,
            has_column: false,
            panel_seen: None,
            rows_seen: None,
            dropped: None,
            dragging: None,
            reveal: None,
            list_seen: (0.0, 0.0),
            standby: None,
            adding: false,
            meters: HashMap::new(),
            voice_meters: HashMap::new(),
            played: None,
            shape: super::part::Seen::default(),
            shapes: super::shape::Shown::default(),
            proposing: super::propose::Proposing::default(),
            copied: super::settings_of::Copied::default(),
            find: None,
            copying: None,
            reading: None,
            check_closed: false,
            pause_key_closed: false,
            touch: false,
            monitors: Vec::new(),
            keeps_shows: false,
            shows: super::shows::Shelf::default(),
            other: super::remote::Other::default(),
            size: Size::Wide,
            middle_seen: egui::Rect::NOTHING,
            tab: super::part::Tab::Part,
            section: super::settings::Section::default(),
            details: false,
            now: 0.0,
        }
    }

    /// `now`: the time of the window library, in seconds.
    pub fn receive(&mut self, message: ToInterface, now: f64) {
        if message == ToInterface::ConfirmClose {
            self.page = Page::Closing;
            self.capturing = None;
            return;
        }
        if let ToInterface::Learnt(trigger) = message {
            self.learning = None;
            if let Some(Capturing::Control(action)) = self.capturing {
                self.capturing = None;
                self.change_config(|config| config.control.bind(action, Some(trigger)));
            }
            return;
        }
        if matches!(
            message,
            ToInterface::Show(_) | ToInterface::Files(_) | ToInterface::Config(_)
        ) {
            self.shapes.look_again();
        }
        let language = self.view.config.interface.language.clone();
        let before = self.view.show.clone();
        let was_locked = self.view.is_locked();
        // The same ids are of other cues there.
        if matches!(&message, ToInterface::Show(show) if show.id != self.view.id) {
            self.marked = super::several::Marked::default();
            self.proposing.forget();
        }
        // Another one was opened: it is what the operator wants to see.
        if let ToInterface::Show(show) = &message
            && show.id != self.view.id
            && self.page == Page::Shows
        {
            self.page = Page::List;
        }
        self.view.receive(message, now, &widgets::clock());
        if self.view.config.interface.language != language {
            self.tr = I18n::new(&self.view.config.interface.language);
        }
        if !std::sync::Arc::ptr_eq(&before, &self.view.show) {
            if self.adding {
                self.select_new(&before);
            }
            self.proposing.entered(&before, &self.view.show);
            let show = &self.view.show;
            self.selected = self.selected.filter(|selected| match selected {
                Selected::Cue(cue) => show.cue(*cue).is_some(),
                Selected::Scene(scene) => show.scene(*scene).is_some(),
            });
        }
        if self.view.is_locked() && !was_locked {
            self.check_closed = false;
            self.pause_key_closed = false;
        }
        if self.standby != self.view.state.standby {
            self.standby = self.view.state.standby;
            self.reveal = self.standby.map(Selected::Cue);
        }
    }

    /// Selects the first row that was not in the show.
    fn select_new(&mut self, before: &fl_model::Show) {
        let new = self.view.show.rows().find_map(|row| match row {
            Row::Cue(cue) => before
                .cue(cue.id)
                .is_none()
                .then_some(Selected::Cue(cue.id)),
            Row::Scene(scene) => before
                .scene(scene.id)
                .is_none()
                .then_some(Selected::Scene(scene.id)),
        });
        let mut buttons = self.view.show.panel.iter().map(|button| button.cue.id);
        let button = buttons.find(|cue| before.cue(*cue).is_none());
        let new = new.or(button.map(Selected::Cue));
        if new.is_some() {
            self.adding = false;
            if let Some(Selected::Cue(cue)) = new {
                self.unfold_to(cue);
            }
            self.selected = new;
            self.reveal = new;
            // Several at once are all selected, to be moved together.
            let cues = self.view.show.cues.iter().map(|cue| cue.id);
            let cues = cues.filter(|cue| before.cue(*cue).is_none());
            self.marked = super::several::Marked::default();
            self.marked.cues = cues.collect();
        }
    }

    /// The engine is there, or is not. A question that it asked goes with it.
    pub fn set_link(&mut self, link: Link) {
        if link == Link::Ready {
            let was_lost = self.view.link == Link::Lost;
            self.view.link = link;
            if was_lost && self.view.controls.is_none() {
                let notice = ToInterface::Notice(LinkNotice::AnotherEngine);
                self.view.receive(notice, self.now, &widgets::clock());
            }
        } else {
            self.view.lose(link);
            // Another engine would do what this press says.
            self.learning = None;
            if matches!(self.capturing, Some(Capturing::Control(_))) {
                self.capturing = None;
            }
        }
        if self.page == Page::Closing {
            self.page = Page::List;
        }
    }

    /// What the operator asked for since the last call.
    pub fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    pub(super) fn ask(&mut self, request: Request) {
        self.requests.push(request);
    }

    pub(super) fn command(&mut self, command: Command) {
        // The other computer does not take it (R67): it is said here.
        let changes = matches!(
            command,
            Command::Edit(_) | Command::Undo | Command::Redo | Command::SetMode(_)
        );
        if changes && self.view.controls.is_some() {
            self.can_change();
            return;
        }
        self.ask(Request::Engine(ToEngine::command(command, Instant::now())));
    }

    /// Whether the show can be changed. If not, it says so (R51).
    pub(super) fn can_change(&mut self) -> bool {
        if self.view.is_locked() {
            let locked = EngineNotice::Show(Notice::Locked);
            let notice = ToInterface::Notice(LinkNotice::Engine(locked));
            self.view.receive(notice, self.now, "");
        }
        !self.view.is_locked()
    }

    pub(super) fn open_show(&mut self) {
        if self.can_change() {
            self.ask(Request::OpenShow);
        }
    }

    pub(super) fn edit(&mut self, edit: Edit) {
        self.command(Command::Edit(edit));
    }

    pub(super) fn change_config(&mut self, change: impl FnOnce(&mut Config)) {
        let mut config = self.view.config.clone();
        change(&mut config);
        config.clamp();
        if config != self.view.config {
            if config.interface.language != self.view.config.interface.language {
                self.tr = I18n::new(&config.interface.language);
            }
            self.view.set_config(config.clone());
            self.ask(Request::Engine(ToEngine::SetConfig(Box::new(config))));
        }
    }

    /// In the headphones (R58). `None`: nothing more.
    pub(super) fn listen(&mut self, cue: Option<CueId>, from_secs: Option<f64>) {
        self.ask(Request::Engine(ToEngine::Listen { cue, from_secs }));
    }

    pub(super) fn listen_button(&mut self, ui: &mut egui::Ui, id: CueId) {
        // The headphones are of the other computer.
        if self.view.controls.is_some() {
            return;
        }
        let now = self.view.state.listening;
        let is_on = now.is_some_and(|now| now.cue == id);
        let says = self.tr.t(if is_on {
            "listen-stop-long"
        } else {
            "listen-more"
        });
        let button = egui::Button::new(egui_phosphor::regular::HEADPHONES).selected(is_on);
        let button = ui.add(button).on_hover_text(&says);
        super::controls::named(&button, &says);
        if button.clicked() {
            self.listen((!is_on).then_some(id), None);
        }
    }

    pub(super) fn change_patch(&mut self, change: impl FnOnce(&mut Patch)) {
        let mut patch = Patch::clone(&self.view.patch);
        change(&mut patch);
        if patch != *self.view.patch {
            self.view.patch = std::sync::Arc::new(patch.clone());
            self.ask(Request::Engine(ToEngine::SetPatch(patch)));
        }
    }

    /// Changes a cue as it is now, which may not be as it was when the
    /// operator started.
    pub(super) fn change_cue(&mut self, id: CueId, change: impl FnOnce(&mut Cue)) {
        let Some(old) = self.view.show.cue(id) else {
            return;
        };
        let mut cue = old.clone();
        change(&mut cue);
        if cue != *old {
            self.view.change_cue(&cue);
            self.edit(Edit::UpdateCue(cue));
        }
    }

    pub(super) fn new_show(&mut self) {
        let name = self.tr.t("show-unnamed");
        self.ask(Request::Engine(ToEngine::NewShow { name }));
    }

    pub(super) fn remove_cue(&mut self, cue: CueId) {
        self.edit(Edit::RemoveCue(cue));
    }

    pub(super) fn remove_scene(&mut self, scene: SceneId, with_contents: bool) {
        self.edit(Edit::RemoveScene {
            scene,
            with_contents,
        });
    }

    pub(super) fn select(&mut self, ui: &egui::Ui, selected: Selected) {
        if self.selected.is_none() {
            let wait = ui.ctx().options(|o| o.input_options.max_double_click_delay);
            self.opens = ui.input(|i| i.time) + wait;
            let wait = std::time::Duration::from_secs_f64(wait);
            ui.ctx().request_repaint_after(wait);
        }
        self.selected = Some(selected);
        self.marked = super::several::Marked::default();
        if let Selected::Cue(cue) = selected {
            // The engine prepares it, in case it goes on standby.
            self.ask(Request::Engine(ToEngine::Select(Some(cue))));
        }
    }

    pub fn fold(&mut self, scene: SceneId) {
        self.folded.insert(scene);
    }

    /// Every scene and every group.
    pub(super) fn fold_all(&mut self, fold: bool) {
        self.folded.clear();
        self.folded_groups.clear();
        if fold {
            let show = &self.view.show;
            self.folded.extend(show.scenes.iter().map(|scene| scene.id));
            let groups = show.cues.iter();
            let groups = groups.filter(|cue| matches!(cue.kind, CueKind::Group(_)));
            self.folded_groups.extend(groups.map(|cue| cue.id));
        }
    }

    /// Opens the scenes and the groups that hide a cue.
    pub(super) fn unfold_to(&mut self, cue: CueId) {
        let show = &self.view.show;
        let holders = show.holders(cue);
        self.folded.retain(|scene| !holders.contains(scene));
        let mut inside = show.holder(cue);
        while let Some(group) = inside {
            self.folded_groups.remove(&group);
            inside = show.holder(group);
        }
    }

    /// Selects a row and brings it into view, wherever it is.
    pub(super) fn bring(&mut self, ui: &egui::Ui, selected: Selected) {
        self.page = Page::List;
        if let Selected::Cue(cue) = selected {
            self.unfold_to(cue);
        }
        self.select(ui, selected);
        self.reveal = Some(selected);
    }

    pub(super) fn duplicate(&mut self, cue: CueId) {
        self.adding = true;
        self.edit(Edit::Duplicate(cue));
    }

    /// The row where what is added goes: after what is selected, or at the
    /// end.
    fn place(&self) -> usize {
        let show = &self.view.show;
        let row = match self.selected {
            Some(Selected::Cue(cue)) => show.cue_row(cue),
            Some(Selected::Scene(scene)) => match self.folded.contains(&scene) {
                // What goes in would not be seen.
                true => show.scene_rows(scene).map(|(_, end)| end.saturating_sub(1)),
                false => show.scene_rows(scene).map(|(start, _)| start),
            },
            None => None,
        };
        row.map_or_else(|| show.rows().count(), |row| row + 1)
    }

    /// The group where what is added goes: the one that is selected, or that
    /// of the cue that is (U43).
    fn group_place(&self) -> Option<CueId> {
        let Some(Selected::Cue(cue)) = self.selected else {
            return None;
        };
        let show = &self.view.show;
        show.cue_row(cue)?;
        match show.cue(cue)?.kind {
            CueKind::Group(_) => Some(cue),
            _ => show.holder(cue),
        }
    }

    /// The row where it goes in that group: after the cue that is selected,
    /// or at its end.
    fn place_in(&self, group: CueId, show: &fl_model::Show) -> usize {
        match self.selected {
            Some(Selected::Cue(cue)) if cue != group => self.place(),
            _ => show.cue_end(group).unwrap_or(usize::MAX),
        }
    }

    /// Adds a cue for each file.
    pub fn add_files(&mut self, files: Vec<PathBuf>, place: Place) {
        let mut show = fl_model::Show::clone(&self.view.show);
        self.adding = !files.is_empty();
        let group = self.group_place();
        let start = match group {
            Some(group) => self.place_in(group, &show),
            None => self.place(),
        };
        let matches = self.view.config.analysis.match_new;
        for (index, file) in (start..).zip(files) {
            if matches && !fl_video::is_picture(&file) {
                self.proposing.enter(file.clone());
            }
            let name = file.file_stem().map(|stem| stem.to_string_lossy());
            let kind = kind_of(file.clone(), &show);
            let mut cue = NewCue::new(&name.unwrap_or_default(), kind);
            if place == Place::Panel {
                let index = usize::MAX;
                self.edit(Edit::AddButton {
                    index,
                    cue,
                    page: self.page_seen(),
                });
                continue;
            }
            cue.number = show.next_cue_number(index);
            // The next number counts this one.
            match group {
                Some(group) => {
                    show.insert_into(group, index, cue.clone());
                    self.edit(Edit::AddInto { group, index, cue });
                }
                None => {
                    show.insert(index, cue.clone());
                    self.edit(Edit::AddCue { index, cue });
                }
            }
        }
    }

    pub fn set_file(&mut self, cue: CueId, file: PathBuf) {
        self.proposing.renew(cue);
        self.change_cue(cue, |cue| {
            let of_file = cue.source().and_then(|file| file.file_stem());
            // A name that was that of the file follows it.
            if of_file.is_some_and(|name| name.to_string_lossy() == cue.name) {
                cue.name = String::new();
            }
            cue.set_source(file);
            cue.name = name_of(cue);
        });
    }

    pub(super) fn add_cue(&mut self, name: &str, kind: CueKind, place: Place) {
        let show = &self.view.show;
        let around = self.group_place();
        let in_order = around.is_some_and(|group| show.order(group).is_some());
        let is_apart = match kind {
            // The standby goes to a jump, which is of no group (R110). What
            // acts on another cue would do it as that one starts, or once it
            // has ended.
            CueKind::GoTo(_) | CueKind::Fade(_) | CueKind::Stop(_) | CueKind::Leave(_) => true,
            // Only one after another is there something to delay.
            CueKind::Wait(_) => !in_order,
            _ => false,
        };
        let group = around.filter(|_| !is_apart);
        let index = match (group, around) {
            (Some(group), _) => self.place_in(group, show),
            (None, Some(around)) => show.cue_end(show.outermost(around)).unwrap_or(usize::MAX),
            (None, None) => self.place(),
        };
        let waits = matches!(kind, CueKind::Wait(_));
        let mut cue = NewCue::new(name, kind);
        // By itself it would do nothing (R159).
        if waits && group.is_none() {
            cue.then = Then::Follow { after_ms: 0 };
        }
        if place == Place::Panel {
            self.adding = true;
            let index = usize::MAX;
            self.edit(Edit::AddButton {
                index,
                cue,
                page: self.page_seen(),
            });
            return;
        }
        cue.number = self.view.show.next_cue_number(index);
        self.adding = true;
        self.edit(match group {
            Some(group) => Edit::AddInto { group, index, cue },
            None => Edit::AddCue { index, cue },
        });
    }

    /// `inside`: as a part of the scene where it goes.
    pub(super) fn add_scene(&mut self, inside: bool) {
        let index = self.place();
        let rows: Vec<Row<'_>> = self.view.show.rows().collect();
        let before = rows.get(..index).unwrap_or_default();
        let holder = before.iter().rev().find_map(|row| match row {
            Row::Scene(scene) => Some(scene.depth),
            Row::Cue(_) => None,
        });
        let depth = holder.map_or(0, |depth| depth.saturating_add(inside.into()));
        // After the scene, not in the middle of it.
        let index = if inside {
            index
        } else {
            let after = rows.iter().enumerate().skip(index);
            let next = |row: &Row<'_>| matches!(row, Row::Scene(s) if s.depth <= depth);
            let next = after.into_iter().find(|(_, row)| next(row));
            next.map_or(rows.len(), |(index, _)| index)
        };
        let number = self.view.show.next_scene_number(index, depth);
        let name = self.tr.t("scene-unnamed");
        self.adding = true;
        self.edit(Edit::AddScene {
            index,
            scene: NewScene {
                number,
                name,
                depth,
            },
        });
    }

    /// A text field. What is typed goes to the show when the field is left.
    pub(super) fn text_field(
        &mut self,
        ui: &mut egui::Ui,
        field: Field,
        label: &str,
        current: &str,
        lines: usize,
    ) {
        let label = widgets::field_label(ui, label);
        // Another change of the same text is newer.
        let draft = self
            .draft
            .as_ref()
            .filter(|draft| draft.field == field && draft.was == current);
        let mut text = draft.map_or_else(|| current.to_owned(), |draft| draft.text.clone());
        let edit = if lines > 1 {
            egui::TextEdit::multiline(&mut text).desired_rows(lines)
        } else {
            egui::TextEdit::singleline(&mut text)
        };
        let id = egui::Id::unique(("field", field));
        let edit = edit.id(id).desired_width(f32::INFINITY);
        let response = ui.add(edit).labelled_by(label);
        if response.has_focus() {
            // The one before is finished first.
            if self.draft.as_ref().is_some_and(|old| old.field != field) {
                self.finish_draft();
            }
            self.draft = Some(Draft {
                field,
                text,
                was: current.to_owned(),
                alive: true,
            });
        }
    }

    /// The window is about to close: what is being typed is kept.
    pub fn finish(&mut self) {
        self.finish_draft();
    }

    /// What is being typed is of something that is gone.
    pub(super) fn forget_draft(&mut self) {
        self.draft = None;
    }

    pub(super) fn finish_draft(&mut self) {
        let Some(Draft {
            field, text, was, ..
        }) = self.draft.take()
        else {
            return;
        };
        if text == was {
            return;
        }
        let show = self.view.show.clone();
        match field {
            Field::ShowName => self.edit(Edit::Rename(text)),
            Field::Page => self.rename_page(was, &text),
            // What is gone, or was changed meanwhile, is not written back.
            Field::CueNumber(id) => self.change_cue(id, |cue| replace(&mut cue.number, was, text)),
            Field::CueName(id) => self.change_cue(id, |cue| replace(&mut cue.name, was, text)),
            Field::CueNotes(id) => self.change_cue(id, |cue| replace(&mut cue.notes, was, text)),
            Field::ScreenText(id) => self.change_cue(id, |cue| {
                if let CueKind::Still(StillCue {
                    text: Some(words), ..
                }) = &mut cue.kind
                {
                    replace(&mut words.text, was, text);
                }
            }),
            Field::MessageAddress(id) => self.change_cue(id, |cue| {
                if let CueKind::Message(cue) = &mut cue.kind
                    && let Message::Osc { address, .. } = &mut cue.message
                {
                    replace(address, was, text);
                }
            }),
            Field::MessageArguments(id) => self.change_cue(id, |cue| {
                if let CueKind::Message(cue) = &mut cue.kind
                    && let Message::Osc { arguments, .. } = &mut cue.message
                {
                    replace(arguments, was, text);
                }
            }),
            Field::MessageBytes(id) => self.change_cue(id, |cue| {
                if let CueKind::Message(cue) = &mut cue.kind
                    && let Message::Midi(MidiMessage::Bytes(bytes)) = &mut cue.message
                {
                    replace(bytes, was, text);
                }
            }),
            Field::DestinationName(index) => self.rename_destination(index, &was, &text),
            Field::DestinationHost(index) => self.set_host(index, &was, &text),
            Field::SceneNumber(id) => {
                if let Some(mut scene) = show.scene(id).cloned() {
                    replace(&mut scene.number, was, text);
                    self.edit(Edit::UpdateScene(scene));
                }
            }
            Field::SceneName(id) => {
                if let Some(mut scene) = show.scene(id).cloned() {
                    replace(&mut scene.name, was, text);
                    self.edit(Edit::UpdateScene(scene));
                }
            }
            Field::OutputName(id) => {
                if let Some(output) = show.outputs.iter().find(|output| output.id == id) {
                    let mut output = output.clone();
                    replace(&mut output.name, was, text);
                    self.edit(Edit::UpdateOutput(output));
                }
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        self.now = now;
        if let Some(wait) = self.view.expire(now) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
        }
        self.settle_marks();
        self.keys(&ctx);
        if let Some(draft) = &mut self.draft {
            draft.alive = false;
        }
        let dropped: Vec<PathBuf> = ctx.input_mut(|i| {
            let files = std::mem::take(&mut i.raw.dropped_files);
            files
                .into_iter()
                .filter_map(|file| {
                    Some(file.path().to_path_buf()).filter(|path| path.is_absolute())
                })
                .collect()
        });
        if !dropped.is_empty() && self.can_change() {
            self.dropped = Some((dropped, now));
        }
        self.place_dropped(&ctx);
        (self.panel_seen, self.rows_seen) = (None, None);

        self.size = Size::of(ui.max_rect().size());
        self.details &= self.selected.is_some();
        let column = super::cards::width(ui.max_rect().width());
        let column = column.filter(|_| self.size == Size::Wide);
        self.has_column = column.is_some();
        if self.size == Size::Wide {
            self.wide(ui, column);
        } else {
            self.compact(ui);
        }

        if self.draft.as_ref().is_some_and(|draft| !draft.alive) {
            self.finish_draft();
        }
        self.typing = ctx.text_edit_focused();
        self.learn(&ctx, now);
        self.want_shapes();
        self.match_new();
        self.follow_proposing(&ctx);
    }

    /// Tells the engine whether the next press is to be learnt (R62).
    fn learn(&mut self, ctx: &egui::Context, now: f64) {
        let wanted = matches!(self.capturing, Some(Capturing::Control(_)));
        match self.learning {
            None if wanted => {
                self.learning = Some(now);
                self.ask(Request::Engine(ToEngine::Learn(true)));
            }
            Some(since) if wanted && now - since < LEARN_SECS => {
                let left = LEARN_SECS - (now - since);
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
            Some(_) => {
                self.learning = None;
                self.ask(Request::Engine(ToEngine::Learn(false)));
                if wanted {
                    self.capturing = None;
                }
            }
            None => {}
        }
    }

    /// `column`: the width of the one with what sounds, if there is room.
    fn wide(&mut self, ui: &mut egui::Ui, column: Option<f32>) {
        let line = Stroke::new(1.0, theme::NEUTRAL_800);
        let bar = Frame::new()
            .fill(theme::SURFACE)
            .inner_margin(Margin::symmetric(12, 0));
        Panel::top("bar")
            .exact_size(if self.touch { 48.0 } else { 38.0 })
            .frame(bar)
            .show(ui, |ui| self.bar(ui));
        Panel::top("controls")
            .exact_size(176.0)
            .show_separator_line(false)
            .frame(plain(12, 12))
            .show(ui, |ui| self.controls(ui));
        Panel::top("notices")
            .exact_size(58.0)
            .show_separator_line(false)
            .frame(plain(12, 0))
            .show(ui, |ui| self.notices(ui));
        let boxed = Frame::new().fill(theme::PANEL).stroke(line);
        if let Some(width) = column {
            Panel::bottom("masters")
                .exact_size(super::cards::MASTERS + 10.0)
                .show_separator_line(false)
                .frame(plain(12, 0))
                .show(ui, |ui| {
                    let all = ui.max_rect();
                    let all = all
                        .with_min_y(all.top() + 10.0)
                        .with_max_y(all.bottom() - 4.0);
                    ui.painter().rect_filled(all, 0.0, theme::PANEL);
                    ui.painter()
                        .rect_stroke(all, 0.0, line, egui::StrokeKind::Inside);
                    self.meters(ui, all.shrink2(egui::vec2(12.0, 6.0)));
                });
            Panel::right("sounding-column")
                .exact_size(width)
                .resizable(false)
                .show_separator_line(false)
                .frame(boxed.inner_margin(10).outer_margin(Margin {
                    right: 12,
                    top: 10,
                    ..Margin::ZERO
                }))
                .show(ui, |ui| self.sounding_column(ui));
        } else {
            self.sounding_strip(ui);
        }
        let free = ui.available_rect_before_wrap();
        // With the panel open there is no room for the details at its side.
        let floats = column.is_some()
            && self.panel_is_open()
            && free.width() - DETAILS < super::panel::BOTH + 24.0;
        if self.shows_details() && !floats {
            Panel::right("editor")
                .exact_size(DETAILS)
                .resizable(false)
                .show_separator_line(false)
                .frame(boxed.inner_margin(14).outer_margin(Margin {
                    right: 12,
                    top: 10,
                    ..Margin::ZERO
                }))
                .show(ui, |ui| self.editor(ui));
        }
        let middle = self.middle(ui.available_width() - 24.0);
        let details = (self.shows_details() && floats).then_some(free);
        let mut border = None;
        if let (true, Middle::Both(width)) = (self.shows_list(), middle) {
            let panel = Panel::right("panel")
                .exact_size(width)
                .resizable(false)
                .show_separator_line(false)
                .frame(boxed.outer_margin(Margin {
                    right: 12,
                    top: 10,
                    ..Margin::ZERO
                }))
                .show(ui, |ui| self.panel(ui));
            border = Some(panel.response.rect);
        }
        let only_panel = middle == Middle::Panel;
        let around = Margin {
            left: 12,
            right: 12,
            top: 10,
            bottom: 0,
        };
        let middle = boxed.outer_margin(around);
        egui::CentralPanel::default()
            .frame(match self.shows_list() {
                true => middle,
                false => middle.inner_margin(18),
            })
            .show(ui, |ui| match self.shows_list() {
                true if only_panel => {
                    self.find_bar(ui);
                    self.panel(ui);
                }
                _ => self.in_middle(ui),
            });
        if let Some(rect) = border {
            self.panel_border(ui, rect);
        }
        if let Some(free) = details {
            self.details_window(ui.ctx(), free);
        }
        self.page_window(ui.ctx(), free);
    }

    fn shows_details(&self) -> bool {
        self.shows_list() && self.selected.is_some() && self.now >= self.opens
    }

    /// What sounds and the outputs, under the list of a window without room
    /// for the column.
    fn sounding_strip(&mut self, ui: &mut egui::Ui) {
        // What is projected has a row of its own, from the start: nothing
        // moves in the show.
        let is_projected = self.view.show.all_cues().any(|cue| cue.is_seen());
        Panel::bottom("sounding")
            .exact_size(if is_projected { 200.0 } else { 168.0 })
            .show_separator_line(false)
            .frame(plain(12, 10))
            .show(ui, |ui| self.sounding(ui));
    }

    /// Files go where they were dropped (U23). The systems say it only when
    /// the pointer moves again.
    fn place_dropped(&mut self, ctx: &egui::Context) {
        let Some((files, since)) = &mut self.dropped else {
            return;
        };
        let at = ctx.input(|i| {
            let mut events = i.events.iter().rev();
            events.find_map(|event| match event {
                egui::Event::PointerMoved(at) => Some(*at),
                _ => None,
            })
        });
        let left = DROP_SECS - (self.now - *since);
        if at.is_none() && left > 0.0 {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
            return;
        }
        let files = std::mem::take(files);
        self.dropped = None;
        let is_in = |rect: Option<egui::Rect>| rect.zip(at).is_some_and(|(r, at)| r.contains(at));
        let is_alone = self.panel_seen.is_some() && self.rows_seen.is_none();
        let place = match is_in(self.panel_seen) || is_alone {
            true => Place::Panel,
            false => Place::List,
        };
        if self.can_change() {
            self.ask(Request::Add(files, place));
        }
    }

    /// Where there is room, what is open is a window over the list (U48).
    pub(super) fn shows_list(&self) -> bool {
        self.page == Page::List || self.is_window()
    }

    pub(super) fn is_window(&self) -> bool {
        self.size == Size::Wide && !matches!(self.page, Page::List | Page::Closing)
    }

    /// Whether its keys act: what is open over it may not let see what they do.
    pub(super) fn acts_on_list(&self) -> bool {
        self.shows_list() && matches!(self.page, Page::List | Page::Part(_))
    }

    /// What is in the middle: the list, or what takes its place.
    pub(super) fn in_middle(&mut self, ui: &mut egui::Ui) {
        self.middle_seen = ui.max_rect();
        match self.shows_list() {
            true => self.list(ui),
            false => self.page(ui),
        }
    }

    pub(super) fn page(&mut self, ui: &mut egui::Ui) {
        match self.page {
            Page::List => {}
            Page::Part(cue) => {
                egui::ScrollArea::vertical()
                    .id_salt("part")
                    .auto_shrink(false)
                    .show(ui, |ui| self.part_page(ui, cue));
            }
            Page::Outputs => self.scroll(ui, "outputs", Self::outputs),
            Page::Mixer => self.mixer(ui),
            Page::Settings => self.scroll(ui, "settings", Self::settings),
            Page::Check => self.scroll(ui, "check", Self::check_page),
            Page::Portable => self.scroll(ui, "portable", Self::portable_page),
            Page::Shows => self.scroll(ui, "shows", Self::shows_page),
            Page::Remote => self.scroll(ui, "remote", Self::remote_page),
            Page::About => self.scroll(ui, "about", Self::about),
            Page::Closing => self.closing(ui),
        }
    }

    fn scroll(&mut self, ui: &mut egui::Ui, name: &str, page: fn(&mut Self, &mut egui::Ui)) {
        egui::ScrollArea::vertical()
            .id_salt(name)
            .auto_shrink(false)
            .show(ui, |ui| page(self, ui));
    }

    /// The title of a page and the way back to the list.
    pub(super) fn page_title(&mut self, ui: &mut egui::Ui, title: &str) {
        // A window has its own.
        if self.is_window() {
            return;
        }
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(self.tr.t("page-back")).clicked() {
                    self.page = Page::List;
                    self.capturing = None;
                }
                // A long title takes more lines, and the button stays.
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    widgets::heading(ui, title);
                });
            });
        });
        ui.add_space(8.0);
    }

    fn closing(&mut self, ui: &mut egui::Ui) {
        widgets::heading(ui, &self.tr.t("closing-title"));
        widgets::note(ui, &self.tr.t("closing-text"));
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui.button(self.tr.t("closing-cancel")).clicked() {
                self.page = Page::List;
            }
            if ui.button(self.tr.t("closing-stop")).clicked() {
                self.ask(Request::Engine(ToEngine::Close { stop: true }));
            }
        });
    }
}

/// Unless another change came first.
fn replace(place: &mut String, was: String, new: String) {
    if *place == was {
        *place = new;
    }
}

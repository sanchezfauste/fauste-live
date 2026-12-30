//! The keys of the show (U1).

use std::time::Instant;

use egui::{Event, Key, Modifiers};
use fl_link::ToEngine;
use fl_model::{Command, Edit, KeysConfig};

use super::screen::{Capturing, Request, Screen, Selected};
use super::several::ToAll;

/// What a key of the show does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Go,
    Stop,
    Next,
    Previous,
    /// It pauses all, or all goes on (U27).
    Pause,
    /// They turn the pages of the panel (U54).
    PageNext,
    PagePrevious,
}

impl Action {
    pub const ALL: [Self; 7] = [
        Self::Go,
        Self::Stop,
        Self::Pause,
        Self::Next,
        Self::Previous,
        Self::PageNext,
        Self::PagePrevious,
    ];

    pub fn name(self, keys: &KeysConfig) -> &str {
        match self {
            Self::Go => &keys.go,
            Self::Stop => &keys.stop,
            Self::Next => &keys.next,
            Self::Previous => &keys.previous,
            Self::Pause => &keys.pause,
            Self::PageNext => &keys.page_next,
            Self::PagePrevious => &keys.page_previous,
        }
    }

    fn name_mut(self, keys: &mut KeysConfig) -> &mut String {
        match self {
            Self::Go => &mut keys.go,
            Self::Stop => &mut keys.stop,
            Self::Next => &mut keys.next,
            Self::Previous => &mut keys.previous,
            Self::Pause => &mut keys.pause,
            Self::PageNext => &mut keys.page_next,
            Self::PagePrevious => &mut keys.page_previous,
        }
    }

    fn of(key: Key, keys: &KeysConfig) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|action| Key::from_name(action.name(keys)) == Some(key))
    }
}

/// Gives a key to an action. The one that had it takes the other, so that no
/// key does two things.
pub fn assign(keys: &mut KeysConfig, action: Action, key: Key) {
    let old = action.name(keys).to_owned();
    if let Some(other) = Action::of(key, keys) {
        *other.name_mut(keys) = old;
    }
    *action.name_mut(keys) = key.name().to_owned();
}

/// With no other key that changes its meaning.
fn alone(modifiers: Modifiers) -> bool {
    !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd)
}

impl Screen {
    /// Takes the keys of the show before any control sees them, so that Space
    /// never presses a button too.
    pub(super) fn keys(&mut self, ctx: &egui::Context) {
        let of_a_key = |what: &Capturing| !matches!(what, Capturing::Control(_));
        if let Some(what) = self.capturing.filter(of_a_key) {
            let key = ctx.input_mut(|i| {
                let mut found = None;
                i.events.retain(|event| match event {
                    Event::Key { key, pressed, .. } => {
                        if *pressed && found.is_none() {
                            found = Some(*key);
                        }
                        false
                    }
                    Event::Text(_) => false,
                    _ => true,
                });
                found
            });
            if let Some(key) = key {
                self.capturing = None;
                self.captured(what, key);
            }
            return;
        }
        // The library leaves the field when it sees Escape, before this runs:
        // what counts is what was so when the key went down.
        if self.typing || ctx.text_edit_focused() {
            return;
        }
        let menu = egui::Popup::is_any_open(ctx);
        let mut keys = self.view.config.interface.keys.clone();
        for action in [Action::Pause, Action::PageNext, Action::PagePrevious] {
            if self.key_is_taken(action) {
                action.name_mut(&mut keys).clear();
            }
        }
        let now = Instant::now();
        let mut commands = Vec::new();
        let mut turns = 0;
        ctx.input_mut(|i| {
            i.events.retain(|event| {
                let Event::Key {
                    key,
                    pressed: true,
                    repeat,
                    modifiers,
                    ..
                } = event
                else {
                    return true;
                };
                let action = Action::of(*key, &keys).filter(|_| alone(*modifiers));
                // An open menu closes with Escape, as a field does.
                if menu && *key == Key::Escape {
                    return true;
                }
                commands.push(match action {
                    Some(Action::Go) => Command::Go { repeat: *repeat },
                    // Held down it must not become a panic.
                    Some(Action::Stop) if *repeat => return false,
                    Some(Action::Stop) => Command::FadeStopAll,
                    Some(Action::Pause) if *repeat => return false,
                    Some(Action::Pause) => self.pause_or_resume(),
                    Some(Action::Next) => Command::StandbyNext,
                    Some(Action::Previous) => Command::StandbyPrevious,
                    Some(turn @ (Action::PageNext | Action::PagePrevious)) => {
                        // What scrolls has these keys too.
                        if !self.turns_pages() {
                            return true;
                        }
                        turns += if turn == Action::PageNext { 1 } else { -1 };
                        return false;
                    }
                    None => {
                        let mut panel = self.view.show.panel.iter();
                        let button = panel
                            .find(|button| Key::from_name(&button.key) == Some(*key))
                            .filter(|_| alone(*modifiers));
                        match button {
                            Some(_) if *repeat => return false,
                            Some(button) => Command::Press(button.cue.id),
                            None => return true,
                        }
                    }
                });
                false
            });
        });
        for command in commands {
            self.ask(Request::Engine(ToEngine::command(command, now)));
        }
        if turns != 0 {
            self.turn_page(turns);
        }
        self.shortcuts(ctx);
    }

    /// A button of the panel had the key before the application gave it a
    /// use. It keeps it (U27).
    pub(super) fn key_is_taken(&self, action: Action) -> bool {
        let key = Key::from_name(action.name(&self.view.config.interface.keys));
        let mut panel = self.view.show.panel.iter();
        key.is_some() && panel.any(|button| Key::from_name(&button.key) == key)
    }

    /// What the control of the pause does now.
    pub(super) fn pause_or_resume(&self) -> Command {
        if self.view.can_pause() || self.view.paused().is_empty() {
            Command::PauseAll
        } else {
            Command::ResumeAll
        }
    }

    fn captured(&mut self, what: Capturing, key: Key) {
        match what {
            Capturing::Show(action) => {
                self.change_config(|config| assign(&mut config.interface.keys, action, key));
            }
            // The keys of the show are of the show: they only leave it as it was.
            Capturing::Button(_) if Action::of(key, &self.view.config.interface.keys).is_some() => {
            }
            Capturing::Control(_) => {}
            Capturing::Button(cue) => {
                if let Some(button) = self.view.show.button(cue) {
                    let (key, again) = (key.name().to_owned(), button.again);
                    let page = button.page.clone();
                    self.edit(Edit::UpdateButton {
                        cue,
                        key,
                        again,
                        page,
                    });
                }
            }
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let shift = Modifiers::COMMAND | Modifiers::SHIFT;
        let taken = |modifiers, key| ctx.input_mut(|i| i.consume_key(modifiers, key));
        // The one with more keys first, because the other would take it too.
        let redo = taken(shift, Key::Z) || taken(Modifiers::COMMAND, Key::Y);
        let undo = taken(Modifiers::COMMAND, Key::Z);
        let open = taken(Modifiers::COMMAND, Key::O);
        let new = taken(Modifiers::COMMAND, Key::N);
        let find = taken(Modifiers::COMMAND, Key::F);
        let duplicate = self.acts_on_list() && taken(Modifiers::COMMAND, Key::D);
        let all = self.acts_on_list() && taken(Modifiers::COMMAND, Key::A);
        // What is deleted must be seen.
        let delete = self.acts_on_list() && taken(Modifiers::NONE, Key::Delete);
        if redo {
            self.command(Command::Redo);
        }
        if undo {
            self.command(Command::Undo);
        }
        if open {
            self.open_show();
        }
        if new {
            self.new_show();
        }
        if find {
            self.open_find();
        }
        if all {
            self.mark_all();
        }
        let several = self.several();
        if let Some(cues) = several.filter(|_| duplicate || delete) {
            let what = if delete {
                ToAll::Remove
            } else {
                ToAll::Duplicate
            };
            self.do_to_all(cues, what);
            return;
        }
        if duplicate && let Some(Selected::Cue(cue)) = self.selected {
            self.duplicate(cue);
        }
        if delete && let Some(selected) = self.selected {
            match selected {
                Selected::Cue(cue) => self.remove_cue(cue),
                Selected::Scene(scene) => self.remove_scene(scene, false),
            }
        }
    }

    /// The name of a key, in the language of the screen.
    pub(super) fn key_name(&self, name: &str) -> String {
        match name {
            "Space" => self.tr.t("key-space"),
            "Escape" => self.tr.t("key-escape"),
            "Down" => "↓".to_owned(),
            "Up" => "↑".to_owned(),
            other => other.to_owned(),
        }
    }
}

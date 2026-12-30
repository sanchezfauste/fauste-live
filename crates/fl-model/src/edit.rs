use std::collections::HashMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::scene::{self, Item};
use crate::{
    Again, AudioCue, Button, Cue, CueId, CueKind, FadeCue, Layout, NewCue, NewScene, Output,
    OutputId, Scene, SceneId, Show,
};

/// A change of the show. One that names something that is not there does
/// nothing. The indexes count the rows of [`Show::rows`], and `to` those that
/// are left without what moves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Edit {
    Rename(String),
    AddCue {
        index: usize,
        cue: NewCue,
    },
    RemoveCue(CueId),
    RemoveCues(Vec<CueId>),
    MoveCue {
        cue: CueId,
        to: usize,
    },
    /// Together, in the order that they had.
    MoveCues {
        cues: Vec<CueId>,
        to: usize,
    },
    UpdateCue(Cue),
    /// Several, in one step of undo.
    UpdateCues(Vec<Cue>),
    /// A copy after a cue, or after a button without its key (R111).
    Duplicate(CueId),
    /// Copies of cues of the list, together after the last of them (R151).
    DuplicateCues(Vec<CueId>),
    /// To the panel. The indexes count its buttons.
    AddButton {
        index: usize,
        cue: NewCue,
        page: String,
    },
    MoveButton {
        cue: CueId,
        to: usize,
    },
    /// How it is pressed. Its cue changes with `UpdateCue`.
    UpdateButton {
        cue: CueId,
        key: String,
        again: Again,
        page: String,
    },
    /// Does nothing if there is one with the new name.
    RenamePage {
        from: String,
        to: String,
    },
    AddScene {
        index: usize,
        scene: NewScene,
    },
    /// Its number, its name and its level. The scenes that it holds change
    /// their level with it.
    UpdateScene(Scene),
    /// With all that it holds.
    MoveScene {
        scene: SceneId,
        to: usize,
    },
    RemoveScene {
        scene: SceneId,
        with_contents: bool,
    },
    /// All that a scene holds, or the whole show.
    Renumber(Option<SceneId>),
    AddOutput {
        name: String,
        layout: Layout,
    },
    UpdateOutput(Output),
    RemoveOutput(OutputId),
}

impl Edit {
    pub(crate) fn apply(self, show: &mut Show) {
        match self {
            Self::Rename(name) => show.name = name,
            Self::AddCue { index, cue } => {
                show.insert(index, cue);
            }
            Self::RemoveCue(id) => remove_cues(show, &[id]),
            Self::RemoveCues(ids) => remove_cues(show, &ids),
            Self::MoveCue { cue, to } => move_cues(show, &[cue], to),
            Self::MoveCues { cues, to } => move_cues(show, &cues, to),
            Self::UpdateCue(new) => update_cue(show, new),
            Self::UpdateCues(new) => {
                for new in new {
                    update_cue(show, new);
                }
            }
            Self::Duplicate(id) => duplicate(show, id),
            Self::DuplicateCues(ids) => duplicate_cues(show, &ids),
            Self::AddButton { index, cue, page } => {
                show.insert_button(index, cue, page);
            }
            Self::MoveButton { cue, to } => {
                let from = show.panel.iter().position(|b| b.cue.id == cue);
                if let Some(from) = from {
                    let moved = show.panel.remove(from);
                    show.panel.insert(to.min(show.panel.len()), moved);
                }
            }
            Self::RenamePage { from, to } => {
                if !show.pages().contains(&to.as_str()) {
                    for button in show.panel.iter_mut().filter(|b| b.page == from) {
                        button.page.clone_from(&to);
                    }
                }
            }
            Self::UpdateButton {
                cue,
                key,
                again,
                page,
            } => {
                if show.button(cue).is_none() {
                    return;
                }
                for button in &mut show.panel {
                    if button.cue.id == cue {
                        button.key.clone_from(&key);
                        button.again = again;
                        button.page.clone_from(&page);
                    } else if button.key == key {
                        // One key does one thing.
                        button.key.clear();
                    }
                }
            }
            Self::AddScene { index, scene } => {
                show.insert_scene(index, scene);
            }
            Self::UpdateScene(new) => update_scene(show, new),
            Self::MoveScene { scene, to } => move_scene(show, scene, to),
            Self::RemoveScene {
                scene,
                with_contents,
            } => remove_scene(show, scene, with_contents),
            Self::Renumber(scene) => {
                let mut items = show.items();
                let holder = scene.map(|id| scene::position(&items, id));
                // A scene that is not there is not the whole show.
                if holder != Some(None) {
                    scene::renumber(&mut items, holder.flatten());
                    show.set_items(items);
                }
            }
            Self::AddOutput { name, layout } => {
                show.add_output(&name, layout);
            }
            Self::UpdateOutput(new) => {
                if let Some(output) = show.outputs.iter_mut().find(|o| o.id == new.id) {
                    *output = new;
                }
            }
            Self::RemoveOutput(id) => remove_output(show, id),
        }
    }
}

fn remove_cues(show: &mut Show, ids: &[CueId]) {
    let mut items = show.items();
    items.retain(|item| !is_any(item, ids));
    show.set_items(items);
    show.panel.retain(|button| !ids.contains(&button.cue.id));
}

fn move_cues(show: &mut Show, ids: &[CueId], to: usize) {
    let (moved, mut items): (Vec<Item>, Vec<Item>) =
        show.items().into_iter().partition(|item| is_any(item, ids));
    let to = to.min(items.len());
    items.splice(to..to, moved);
    show.set_items(items);
}

fn duplicate(show: &mut Show, id: CueId) {
    let Some(index) = show.panel.iter().position(|b| b.cue.id == id) else {
        duplicate_cues(show, &[id]);
        return;
    };
    let new = CueId(show.free_id());
    if let Some(button) = show.panel.get(index).cloned() {
        let mut copy = Cue::clone(&button.cue);
        copy.id = new;
        copy.at = None;
        let button = Button {
            cue: Arc::new(copy),
            key: String::new(),
            ..button
        };
        show.panel.insert(index + 1, button);
    }
}

fn duplicate_cues(show: &mut Show, ids: &[CueId]) {
    let mut items = show.items();
    let Some(last) = items.iter().rposition(|item| is_any(item, ids)) else {
        return;
    };
    let mut copies: Vec<Cue> = Vec::new();
    let mut new_ids: HashMap<CueId, CueId> = HashMap::new();
    for item in &items {
        if let Item::Cue(cue) = item
            && ids.contains(&cue.id)
        {
            let mut copy = Cue::clone(cue);
            copy.id = CueId(show.free_id());
            // Nothing is fired twice by mistake (R111).
            copy.at = None;
            new_ids.insert(cue.id, copy.id);
            copies.push(copy);
        }
    }
    for (row, mut copy) in (last + 1..).zip(copies) {
        for target in copy.kind.targets_mut() {
            if let Some(new) = new_ids.get(target) {
                *target = *new;
            }
        }
        copy.number = scene::next_cue_number(&items, row);
        items.insert(row, Item::Cue(Arc::new(copy)));
    }
    show.set_items(items);
}

fn is_any(item: &Item, ids: &[CueId]) -> bool {
    matches!(item, Item::Cue(cue) if ids.contains(&cue.id))
}

fn update_cue(show: &mut Show, new: Cue) {
    if let Some(cue) = show.all_cues_mut().find(|cue| cue.id == new.id) {
        *cue = Arc::new(new);
    }
}

fn update_scene(show: &mut Show, new: Scene) {
    let mut items = show.items();
    let Some(start) = scene::position(&items, new.id) else {
        return;
    };
    let end = scene::block_end(&items, start);
    let Some(old) = show.scene(new.id).map(|scene| scene.depth) else {
        return;
    };
    for item in items.iter_mut().take(end).skip(start) {
        if let Item::Scene(scene) = item {
            let inside = scene.depth.saturating_sub(old);
            scene.depth = new.depth.saturating_add(inside);
            if scene.id == new.id {
                scene.number.clone_from(&new.number);
                scene.name.clone_from(&new.name);
            }
        }
    }
    show.set_items(items);
}

fn move_scene(show: &mut Show, id: SceneId, to: usize) {
    let mut items = show.items();
    let Some(start) = scene::position(&items, id) else {
        return;
    };
    let Some(depth) = show.scene(id).map(|scene| scene.depth) else {
        return;
    };
    let end = scene::block_end(&items, start);
    let moved: Vec<Item> = items.drain(start..end).collect();
    let to = scene::landing(&items, to, depth);
    items.splice(to..to, moved);
    show.set_items(items);
}

fn remove_scene(show: &mut Show, id: SceneId, with_contents: bool) {
    let mut items = show.items();
    let Some(start) = scene::position(&items, id) else {
        return;
    };
    let end = if with_contents {
        scene::block_end(&items, start)
    } else {
        start + 1
    };
    items.drain(start..end);
    show.set_items(items);
}

fn remove_output(show: &mut Show, id: OutputId) {
    show.outputs.retain(|output| output.id != id);
    for cue in show.all_cues_mut() {
        let sends = match &cue.kind {
            CueKind::Audio(audio) => &audio.sends,
            CueKind::Fade(fade) => &fade.sends,
            _ => continue,
        };
        if !sends.iter().any(|send| send.output == id) {
            continue;
        }
        if let CueKind::Audio(AudioCue { sends, .. }) | CueKind::Fade(FadeCue { sends, .. }) =
            &mut Arc::make_mut(cue).kind
        {
            sends.retain(|send| send.output != id);
        }
    }
}

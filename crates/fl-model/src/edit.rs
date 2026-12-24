use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{Cue, CueId, CueKind, Layout, NewCue, Output, OutputId, Show};

/// A change of the show. One that names something that is not there does
/// nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Edit {
    Rename(String),
    AddCue { index: usize, cue: NewCue },
    RemoveCue(CueId),
    MoveCue { cue: CueId, to: usize },
    UpdateCue(Cue),
    AddOutput { name: String, layout: Layout },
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
            Self::RemoveCue(id) => show.cues.retain(|cue| cue.id != id),
            Self::MoveCue { cue, to } => {
                if let Some(from) = show.position(cue) {
                    let moved = show.cues.remove(from);
                    show.cues.insert(to.min(show.cues.len()), moved);
                }
            }
            Self::UpdateCue(new) => {
                if let Some(cue) = show.cues.iter_mut().find(|cue| cue.id == new.id) {
                    *cue = Arc::new(new);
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

fn remove_output(show: &mut Show, id: OutputId) {
    show.outputs.retain(|output| output.id != id);
    for cue in &mut show.cues {
        let sends_there =
            matches!(&cue.kind, CueKind::Audio(a) if a.sends.iter().any(|s| s.output == id));
        if sends_there && let CueKind::Audio(audio) = &mut Arc::make_mut(cue).kind {
            audio.sends.retain(|send| send.output != id);
        }
    }
}

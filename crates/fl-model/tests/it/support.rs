use std::time::Duration;

use fl_model::{
    Action, AudioCue, Command, Config, ControlConfig, Cue, CueId, CueKind, Curve, Edit, Event,
    FadeCue, Level, Live, NewCue, Notice, Show, StopCue, StopTarget, VoiceId,
};

/// A show under test, with a clock that the test moves.
pub struct Stage {
    pub live: Live,
    pub config: Config,
    pub now: Duration,
}

pub fn audio(name: &str) -> NewCue {
    NewCue::new(
        name,
        CueKind::Audio(AudioCue::new(format!("{name}.wav").into(), &Show::new("x"))),
    )
}

pub fn fade(target: CueId, db: f32, stop_target: bool) -> NewCue {
    NewCue::new(
        "fade",
        CueKind::Fade(FadeCue {
            target,
            level: Some(Level::new(db)),
            sends: Vec::new(),
            duration_ms: 4000,
            curve: Curve::Linear,
            stop_target,
        }),
    )
}

pub fn stop(target: StopTarget, fade_ms: u32) -> NewCue {
    NewCue::new("stop", CueKind::Stop(StopCue { target, fade_ms }))
}

pub fn show(cues: Vec<NewCue>) -> Show {
    let mut show = Show::new("test");
    for cue in cues {
        show.push(cue);
    }
    show
}

impl Stage {
    /// Opens a show whose audio cues are all ready.
    pub fn new(cues: Vec<NewCue>) -> Self {
        let mut stage = Self::loading(cues);
        for id in stage.ids() {
            stage.event(Event::MediaReady(id));
        }
        stage
    }

    /// Opens a show whose audio cues are still loading.
    pub fn loading(cues: Vec<NewCue>) -> Self {
        Self {
            live: Live::new(show(cues), None),
            config: Config::default(),
            now: Duration::from_secs(100),
        }
    }

    /// `n` audio cues, ready.
    pub fn with(n: usize) -> Self {
        Self::new((0..n).map(|i| audio(&format!("a{i}"))).collect())
    }

    pub fn ids(&self) -> Vec<CueId> {
        self.live.show().cues.iter().map(|c| c.id).collect()
    }

    pub fn wait(&mut self, ms: u64) {
        self.now += Duration::from_millis(ms);
    }

    pub fn apply(&mut self, command: Command) -> Vec<Action> {
        self.live.apply(command, self.now, &self.config)
    }

    pub fn event(&mut self, event: Event) -> Vec<Action> {
        self.live.on_event(event, self.now, &self.config)
    }

    /// A GO well after the previous one.
    pub fn go(&mut self) -> Vec<Action> {
        self.wait(10_000);
        self.apply(Command::Go { repeat: false })
    }

    /// Lets time go by, attending to what is due every 10 ms.
    pub fn pass(&mut self, ms: u64) -> Vec<Action> {
        let mut actions = Vec::new();
        for _ in 0..ms / 10 {
            self.wait(10);
            actions.extend(self.live.tick(self.now, &self.config));
        }
        actions
    }

    pub fn edit(&mut self, edit: Edit) -> Vec<Action> {
        self.apply(Command::Edit(edit))
    }

    pub fn update(&mut self, id: CueId, change: impl FnOnce(&mut Cue)) -> Vec<Action> {
        let mut cue = self.live.show().cue(id).unwrap().clone();
        change(&mut cue);
        self.edit(Edit::UpdateCue(cue))
    }
}

/// The cues that a list of actions starts.
pub fn started(actions: &[Action]) -> Vec<CueId> {
    actions
        .iter()
        .filter_map(|a| match a {
            Action::Start { cue, .. } => Some(*cue),
            _ => None,
        })
        .collect()
}

pub fn started_voice(actions: &[Action]) -> VoiceId {
    actions
        .iter()
        .find_map(|a| match a {
            Action::Start { voice, .. } => Some(*voice),
            _ => None,
        })
        .expect("a voice starts")
}

pub fn notice(notice: Notice) -> Vec<Action> {
    vec![Action::Notice(notice)]
}

/// A computer with no destinations for messages.
pub static NOWHERE: ControlConfig = ControlConfig {
    midi: false,
    bindings: Vec::new(),
    osc: false,
    osc_port: 9000,
    osc_network: false,
    destinations: Vec::new(),
};

//! What the operator hears in the headphones (spec §4.16). It is no voice of
//! the show, and never goes where the show sounds.

use std::time::Instant;

use fl_model::{CueId, CueKind, DeviceRef, Route, VoiceId};
use serde::{Deserialize, Serialize};

use crate::clip::Clip;
use crate::director::{Director, EngineNotice, Fade, NextPass, Part, Pending, Purpose, Sounding};
use crate::mixer::{Mix, Pan, Voice};
use crate::reader::{Job, PREPARERS};

/// The voices of the show count from 1 and never get here.
const LISTEN: VoiceId = VoiceId(u64::MAX);

/// Why nothing is heard in the headphones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListenNotice {
    /// None were chosen.
    NoHeadphones,
    /// The show uses their channels (R59).
    Shared,
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ListenState {
    pub cue: CueId,
    pub position_secs: f64,
    /// Its file is being read.
    pub loading: bool,
}

#[derive(Default)]
pub(crate) struct Listen {
    now: Option<Listening>,
    /// Those that end in a de-click.
    ending: Vec<Part>,
}

struct Listening {
    cue: CueId,
    route: Route,
    from_secs: Option<f64>,
    /// `None` while its file is read.
    sounding: Option<Sounding>,
}

impl Listen {
    pub fn is_busy(&self) -> bool {
        self.now.is_some() || !self.ending.is_empty()
    }

    pub fn state(&self) -> Option<ListenState> {
        self.now.as_ref().map(|now| ListenState {
            cue: now.cue,
            position_secs: match &now.sounding {
                Some(sounding) => sounding.position_secs(),
                None => now.from_secs.unwrap_or(0.0),
            },
            loading: now.sounding.is_none(),
        })
    }

    /// The devices that it needs open.
    pub fn devices(&self) -> impl Iterator<Item = &DeviceRef> {
        let now = self.now.iter().map(|now| &now.route.device);
        now.chain(self.ending.iter().map(|part| &part.device))
    }

    fn is_on(&self, device: &DeviceRef) -> bool {
        self.now
            .as_ref()
            .is_some_and(|now| now.route.device == *device)
    }
}

impl Director {
    /// Listens to a cue from a moment of its file, or to nothing.
    pub fn listen(&mut self, cue: Option<CueId>, from_secs: Option<f64>, now: Instant) {
        self.stop_listening();
        if let Some(cue) = cue {
            let is_audio = |cue: &fl_model::Cue| matches!(cue.kind, CueKind::Audio(_));
            if !self.live().show().cue(cue).is_some_and(is_audio) {
                return;
            }
            let Some(route) = self.config().listen.route.clone() else {
                self.tell(EngineNotice::Listen(ListenNotice::NoHeadphones));
                return;
            };
            if self.reaches_the_show(&route) {
                self.tell(EngineNotice::Listen(ListenNotice::Shared));
                return;
            }
            tracing::info!(cue = cue.0, "listens");
            self.listen.now = Some(Listening {
                cue,
                route,
                from_secs: from_secs
                    .filter(|secs| secs.is_finite())
                    .map(|s| s.max(0.0)),
                sounding: None,
            });
        }
        self.open_and_close(now);
        self.ask_to_listen();
    }

    /// Whether an output of the show sounds in one of those channels.
    fn reaches_the_show(&self, route: &Route) -> bool {
        self.live().show().outputs.iter().any(|output| {
            let (device, channels) = self.place(output);
            // A device with one channel gets the whole of an output.
            let single = self.bus(&device).is_some_and(|bus| bus.channels == 1);
            device == route.device
                && (single
                    || channels
                        .iter()
                        .any(|channel| route.channels.contains(channel)))
        })
    }

    pub(crate) fn stop_listening(&mut self) {
        self.forget(|purpose| matches!(purpose, Purpose::Listen));
        let Some(now) = self.listen.now.take() else {
            return;
        };
        for part in now.sounding.into_iter().flat_map(|sounding| sounding.parts) {
            self.send_to(&part.device, Mix::Release { voice: LISTEN });
            self.listen.ending.push(part);
        }
    }

    /// After a change of the show, the patch or the configuration (R59).
    pub(crate) fn check_listening(&mut self) {
        let Some(now) = &self.listen.now else {
            return;
        };
        let chosen = self.config().listen.route.as_ref() == Some(&now.route);
        if !chosen || self.live().show().cue(now.cue).is_none() {
            self.stop_listening();
        } else if self.reaches_the_show(&now.route) {
            self.stop_listening();
            self.tell(EngineNotice::Listen(ListenNotice::Shared));
        }
    }

    /// Its device was lost. It never goes to another one.
    pub(crate) fn lost_listening(&mut self, device: &DeviceRef) {
        if self.listen.is_on(device) {
            self.stop_listening();
            self.tell(EngineNotice::Listen(ListenNotice::Lost));
        }
    }

    /// Its device has another rate: it goes on with another clip.
    pub(crate) fn listen_again(&mut self, device: &DeviceRef) {
        if self.listen.is_on(device)
            && let Some(state) = self.listen.state()
        {
            self.forget(|purpose| matches!(purpose, Purpose::Listen));
            if let Some(now) = &mut self.listen.now {
                now.from_secs = Some(state.position_secs);
                now.sounding = None;
            }
        }
    }

    /// Asks for the file, when the show leaves a reader for it (R60) and the
    /// device is open, so that its rate is known.
    pub(crate) fn ask_to_listen(&mut self) {
        let Some(now) = self.listen.now.as_ref().filter(|n| n.sounding.is_none()) else {
            return;
        };
        let is_it = |pending: &Pending| matches!(pending.purpose, Purpose::Listen);
        let ready = self
            .bus(&now.route.device)
            .is_some_and(|bus| !bus.is_away());
        if !ready || self.pending.len() >= PREPARERS - 1 || self.pending.values().any(is_it) {
            return;
        }
        let from_secs = now.from_secs;
        if let Some(job) = self.job(now.cue, &now.route.device) {
            self.submit(Purpose::Listen, Job { from_secs, ..job });
        }
    }

    pub(crate) fn listen_to(&mut self, clip: Result<Clip, String>, rate: u32, now: Instant) {
        let Some((cue, route)) = self.listen.now.as_ref().map(|n| (n.cue, n.route.clone())) else {
            return;
        };
        let clip = match clip {
            Ok(clip) => clip,
            Err(error) => {
                self.stop_listening();
                self.tell(EngineNotice::FileFailed { cue, error });
                return;
            }
        };
        let level = match self.live().show().cue(cue).map(|cue| &cue.kind) {
            Some(CueKind::Audio(audio)) => audio.level.gain(),
            _ => return,
        };
        let Some(channels) = self.bus(&route.device).map(|bus| bus.channels) else {
            return;
        };
        let place = clip.place.clone();
        let (voice, shared) = Voice::new(LISTEN, clip, level, pan(&route, channels));
        self.send_to(&route.device, Mix::Start(voice));
        let part = Part {
            device: route.device,
            rate,
            shared,
            from_secs: 0.0,
            loops_over: 0,
            starved: 0,
            replaced: false,
            again: NextPass::NotAsked,
        };
        if let Some(listening) = &mut self.listen.now {
            listening.sounding = Some(Sounding {
                voice: LISTEN,
                cue,
                parts: vec![part],
                fade: Fade::hold(level, now),
                ways: Vec::new(),
                duck: Fade::hold(1.0, now),
                place,
                leaves: Vec::new(),
                paused: None,
                seek: None,
            });
        }
    }

    /// Notes what ended by itself.
    pub(crate) fn follow_listening(&mut self) {
        let before = self.listen.devices().count();
        if before == 0 {
            return;
        }
        self.listen.ending.retain(|part| !part.shared.ended());
        let ended = |now: &Listening| {
            let mut parts = now.sounding.iter().flat_map(|s| &s.parts);
            parts.any(|part| part.shared.ended())
        };
        if self.listen.now.as_ref().is_some_and(ended) {
            self.listen.now = None;
        }
        if self.listen.devices().count() < before {
            let wanted = self.devices_in_use();
            self.close_unused(&wanted);
        }
    }
}

/// Left and right into the channels chosen, or both into the only one.
fn pan(route: &Route, channels: u16) -> Pan {
    let mut pan = vec![[0.0_f32; 2]; usize::from(channels)];
    let first = route.channels.first();
    let one = channels == 1
        || route
            .channels
            .get(1)
            .is_none_or(|second| Some(second) == first);
    let sides: &[[f32; 2]] = if one {
        &[[0.5, 0.5]]
    } else {
        &[[1.0, 0.0], [0.0, 1.0]]
    };
    for (channel, gains) in route.channels.iter().zip(sides) {
        if let Some(to) = pan.get_mut(usize::from(*channel)) {
            *to = *gains;
        }
    }
    pan.into()
}

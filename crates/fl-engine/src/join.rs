//! A cue that enters on the sample that follows the last one of another
//! (R86). It is an improvement and never a need: without it, the cue starts
//! as any other, as soon as the end of the first one is known.

use std::time::Instant;

use fl_model::{CueId, DeviceRef, Send, VoiceId};

use crate::clip::Place;
use crate::director::{Director, Fade, Part, Prepared, Sounding, Way, gains_of};
use crate::mixer::{Mix, Voice};

/// A voice that waits in the mixers.
pub(crate) struct Joined {
    pub after: VoiceId,
    pub voice: VoiceId,
    pub cue: CueId,
    pub parts: Vec<Part>,
    place: Place,
    gains: [f32; 2],
    /// Its clip can be used only once.
    is_used: bool,
}

impl Director {
    /// Only when it plays where the first one does: two devices have no
    /// sample in common.
    pub(crate) fn join(
        &mut self,
        after: VoiceId,
        voice: VoiceId,
        cue: CueId,
        gains: [f32; 2],
        sends: &[Send],
    ) {
        self.unjoin();
        let devices = self.devices_of(sends);
        let first = self.sounding.iter().find(|s| s.voice == after);
        let all_there = first.is_some_and(|first| {
            let there = |part: &Part, device: &DeviceRef| part.device == *device && !part.replaced;
            let mut devices = devices.iter();
            devices.all(|device| first.parts.iter().any(|part| there(part, device)))
        });
        let mut prepared = self.prepared.remove(&cue).unwrap_or_default();
        let ready = |device| prepared.clips.iter().any(|(on, ..)| on == device);
        if !all_there || devices.is_empty() || !devices.iter().all(ready) {
            self.prepared.insert(cue, prepared);
            return;
        }
        let [level, duck] = gains;
        let mut joined = Joined {
            after,
            voice,
            cue,
            parts: Vec::new(),
            place: Place::default(),
            gains,
            is_used: false,
        };
        let mut kept = Prepared::default();
        for (device, job, clip) in prepared.clips.drain(..) {
            joined.place = clip.place.clone();
            if let Some(again) = clip.share() {
                kept.clips.push((device.clone(), job, again));
            }
            if !devices.contains(&device) {
                continue;
            }
            let pan = self.pan(&gains_of(sends), &device);
            let Some(bus) = self.buses.iter_mut().find(|bus| bus.device == device) else {
                continue;
            };
            let (part, shared) = Voice::new(voice, clip, level, pan);
            bus.send(Mix::Start(part.ducked(duck, duck, 0).after(after)));
            joined.parts.push(Part::new(device, bus.rate, shared));
        }
        joined.is_used = kept.clips.is_empty();
        if !joined.is_used {
            self.prepared.insert(cue, kept);
        }
        self.joined = Some(joined);
    }

    /// The voice that waited sounds, by itself or because it is told to.
    /// Returns whether there was one.
    pub(crate) fn start_joined(
        &mut self,
        voice: VoiceId,
        gains: [f32; 2],
        sends: &[Send],
        now: Instant,
    ) -> bool {
        let Some(joined) = self.joined.take_if(|joined| joined.voice == voice) else {
            return false;
        };
        for part in &joined.parts {
            self.send_to(&part.device, Mix::Begin { voice });
        }
        let [level, duck] = joined.gains;
        self.sounding.push(Sounding {
            voice,
            cue: joined.cue,
            parts: joined.parts,
            fade: Fade::hold(level, now),
            ways: sends.iter().map(|send| Way::hold(*send, now)).collect(),
            duck: Fade::hold(duck, now),
            place: joined.place,
            leaves: Vec::new(),
            paused: None,
            seek: None,
        });
        let [_, lowered] = gains;
        if lowered != duck {
            self.duck(voice, lowered, 0, now);
        }
        if joined.is_used {
            self.must_load(joined.cue, now);
        }
        true
    }

    pub(crate) fn unjoin(&mut self) {
        if let Some(joined) = self.joined.take() {
            let voice = joined.voice;
            for part in &joined.parts {
                self.send_to(&part.device, Mix::Release { voice });
            }
        }
    }

    /// It does not wait any more if a device changed: it starts as any other.
    pub(crate) fn check_joined(&mut self) {
        let Some(joined) = &self.joined else { return };
        let first = self.sounding.iter().find(|s| s.voice == joined.after);
        let is_there = |part: &Part| {
            let same_rate = self.bus(&part.device).is_some_and(|b| b.rate == part.rate);
            let with = |other: &Part| other.device == part.device && !other.replaced;
            same_rate && first.is_some_and(|first| first.parts.iter().any(with))
        };
        let devices = self.devices_of(&self.sends_of(joined.cue));
        let on = |device: &DeviceRef| joined.parts.iter().any(|part| part.device == *device);
        if !joined.parts.iter().all(is_there) || !devices.iter().all(on) {
            self.unjoin();
        }
    }
}

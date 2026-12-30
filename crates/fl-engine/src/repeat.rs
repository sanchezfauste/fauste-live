//! A cue that is heard once more when it reaches its end (R160). Its start is
//! read as soon as it is asked for, and waits in the mixers: no gap is heard.

use std::collections::HashSet;
use std::time::Instant;

use fl_model::{CueId, CueKind, DeviceRef, Event, Voice as LiveVoice, VoiceId};

use crate::clip::Clip;
use crate::director::{Director, NextPass, Purpose, Sounding};
use crate::mixer::{Again, Mix};

impl Director {
    fn repeats(&self, voice: VoiceId) -> bool {
        let is_it = |v: &LiveVoice| v.id == voice && v.repeats && v.stops_at.is_none();
        self.live().voices().iter().any(is_it)
    }

    /// Asks for the next pass of what repeats, on each device where it sounds
    /// and also where it was taken meanwhile.
    pub(crate) fn ask_for_again(&mut self) {
        let mut wanted: Vec<(VoiceId, CueId, DeviceRef)> = Vec::new();
        for sounding in &self.sounding {
            if sounding.seek.is_some() || !self.repeats(sounding.voice) {
                continue;
            }
            for part in &sounding.parts {
                if !part.replaced && matches!(part.again, NextPass::NotAsked) {
                    wanted.push((sounding.voice, sounding.cue, part.device.clone()));
                }
            }
        }
        for (voice, cue, device) in wanted {
            if let Some(job) = self.job(cue, &device) {
                self.change_part(voice, &device, NextPass::Asked);
                self.submit(Purpose::Again { voice, device }, job);
            }
        }
    }

    fn change_part(&mut self, voice: VoiceId, device: &DeviceRef, again: NextPass) {
        let sounding = self.sounding.iter_mut().find(|s| s.voice == voice);
        let mut parts = sounding.into_iter().flat_map(|s| &mut s.parts);
        if let Some(part) = parts.find(|p| p.device == *device && !p.replaced) {
            part.again = again;
        }
    }

    pub(crate) fn goes_on_with(
        &mut self,
        voice: VoiceId,
        device: &DeviceRef,
        rate: u32,
        clip: Clip,
    ) {
        // A device that took another rate meanwhile needs another one.
        if self.bus(device).is_none_or(|bus| bus.rate != rate) {
            self.change_part(voice, device, NextPass::NotAsked);
            return;
        }
        let place = clip.place.clone();
        let (again, shared) = Again::new(clip);
        self.send_to(device, Mix::Again { voice, again });
        // It may have been taken back meanwhile, or be of a part that is new.
        let on = self.repeats(voice);
        self.send_to(device, Mix::Repeat { voice, on });
        self.change_part(voice, device, NextPass::Ready(shared, place));
    }

    /// Takes note of what began again, once it did on every device.
    pub(crate) fn follow_again(&mut self, now: Instant) {
        let mut begun = Vec::new();
        for sounding in &mut self.sounding {
            let has_begun = |again: &NextPass| match again {
                NextPass::Ready(shared, _) => shared.started().is_some(),
                _ => false,
            };
            let mut going = sounding
                .parts
                .iter()
                .filter(|part| !part.replaced && !part.shared.ended())
                .peekable();
            if going.peek().is_none() || !going.all(|part| has_begun(&part.again)) {
                continue;
            }
            // One that did not begin is taken there as to any other device.
            sounding.parts.retain(|part| has_begun(&part.again));
            for part in &mut sounding.parts {
                if let NextPass::Ready(shared, place) = std::mem::take(&mut part.again) {
                    sounding.place = place;
                    part.shared = shared;
                    part.from_secs = 0.0;
                    part.loops_over = 0;
                    part.starved = 0;
                }
            }
            sounding.leaves.clear();
            begun.push(sounding.voice);
        }
        for voice in begun {
            tracing::info!(voice = voice.0, "begins again");
            // What was on its way was for the pass that is over.
            self.forget(|purpose| purpose.voice() == Some(voice));
            self.event(Event::Repeated(voice), now);
            self.move_voices();
        }
    }

    /// Those that ended before their next pass was there: it starts as soon as
    /// it can be read. A little silence is better than none of it.
    pub(crate) fn late_again(&mut self, moving: &HashSet<VoiceId>, now: Instant) -> Vec<VoiceId> {
        let is_late = |sounding: &&Sounding| {
            let ended = sounding.parts.iter().all(|part| part.shared.ended());
            // One that faded out has what it was asked for.
            let faded = sounding.fade.is_out(now);
            ended && !faded && !moving.contains(&sounding.voice) && self.repeats(sounding.voice)
        };
        let late: Vec<(VoiceId, CueId)> = self
            .sounding
            .iter()
            .filter(is_late)
            .map(|s| (s.voice, s.cue))
            .collect();
        for (voice, cue) in &late {
            self.event(Event::Repeated(*voice), now);
            self.seek(*voice, self.start_of(*cue));
        }
        // Without a file to read, it is over.
        let comes = |voice: &VoiceId| {
            let mut all = self.sounding.iter();
            all.any(|s| s.voice == *voice && s.seek.is_some())
        };
        late.into_iter()
            .map(|(voice, _)| voice)
            .filter(comes)
            .collect()
    }

    /// Where a cue starts in its file, in seconds.
    fn start_of(&self, cue: CueId) -> f64 {
        match self.live().show().cue(cue).map(|cue| &cue.kind) {
            Some(CueKind::Audio(audio)) => f64::from(audio.part.from_ms) / 1000.0,
            _ => 0.0,
        }
    }

    /// From where to where a video goes round, when all that is left of it is
    /// before its next pass.
    pub(crate) fn whole_again(&self, sounding: &Sounding) -> Option<(f64, f64)> {
        let end = sounding
            .place
            .end
            .filter(|_| self.repeats(sounding.voice))?;
        Some((self.start_of(sounding.cue), end))
    }
}

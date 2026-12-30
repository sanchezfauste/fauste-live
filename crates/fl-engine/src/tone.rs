//! The tone that tries an output (R77). It is no voice of the show.

use std::f32::consts::TAU;

use fl_model::{DeviceRef, Layout, Level, Mode, Notice, OutputId, Send, VoiceId};

use crate::clip::Clip;
use crate::director::{Director, EngineNotice, Gains, NextPass, Part};
use crate::mixer::{Mix, Pan, Voice};

/// Next to that of the headphones, and far from those of the show.
const TONE: VoiceId = VoiceId(u64::MAX - 1);
const HZ: f32 = 1000.0;
/// The ramps of the tone, so that it does not click.
const RAMP_SECS: f32 = 0.005;

#[derive(Default)]
pub(crate) struct Tone {
    now: Option<(OutputId, Part)>,
}

impl Tone {
    pub fn is_busy(&self) -> bool {
        self.now.is_some()
    }

    pub fn output(&self) -> Option<OutputId> {
        self.now.as_ref().map(|(output, _)| *output)
    }
}

impl Director {
    /// Tries an output, only in rehearsal, or ends the tone that is heard.
    pub fn tone(&mut self, output: Option<OutputId>) {
        self.stop_tone();
        let Some(id) = output else {
            return;
        };
        if self.live().mode() == Mode::Show {
            self.tell(EngineNotice::Show(Notice::Locked));
            return;
        }
        let mut outputs = self.live().show().outputs.iter();
        let Some(output) = outputs.find(|output| output.id == id) else {
            return;
        };
        let layout = output.layout;
        let (device, _) = self.place(output);
        // One that is lost has its own notice.
        let Some(bus) = self.bus(&device).filter(|bus| !bus.is_away()) else {
            return;
        };
        let rate = bus.rate;
        let config = &self.config().output;
        let gain = Level::new(-(config.tone_db as f32)).gain();
        let samples = samples(rate, config.tone_ms, gain, layout);
        let pan = self.pan(&unity(id), &device);
        tracing::info!(output = id.0, "tone");
        let (voice, shared) = Voice::new(TONE, Clip::whole(samples), 1.0, pan);
        self.send_to(&device, Mix::Start(voice));
        let part = Part {
            device,
            rate,
            shared,
            from_secs: 0.0,
            loops_over: 0,
            starved: 0,
            replaced: false,
            again: NextPass::NotAsked,
        };
        self.tone.now = Some((id, part));
    }

    pub(crate) fn stop_tone(&mut self) {
        if let Some((_, part)) = self.tone.now.take() {
            self.send_to(&part.device, Mix::Release { voice: TONE });
        }
    }

    /// After a change of the show or of the patch: it does not follow its
    /// output to another device.
    pub(crate) fn check_tone(&mut self) {
        let Some((id, part)) = &self.tone.now else {
            return;
        };
        let mut outputs = self.live().show().outputs.iter();
        let output = outputs.find(|output| output.id == *id);
        if output.is_none_or(|output| self.place(output).0 != part.device) {
            self.stop_tone();
        }
    }

    /// Its device was lost, or has another rate.
    pub(crate) fn lost_tone(&mut self, device: &DeviceRef) {
        let is_on = |(_, part): &(OutputId, Part)| part.device == *device;
        if self.tone.now.as_ref().is_some_and(is_on) {
            self.stop_tone();
        }
    }

    /// Where it sounds now, as the level of its output changes.
    pub(crate) fn tone_pan(&self) -> Option<(DeviceRef, VoiceId, Pan)> {
        let (id, part) = self.tone.now.as_ref()?;
        let pan = self.pan(&unity(*id), &part.device);
        Some((part.device.clone(), TONE, pan))
    }

    pub(crate) fn follow_tone(&mut self) {
        let ended = |(_, part): &(OutputId, Part)| part.shared.ended();
        if self.tone.now.as_ref().is_some_and(ended) {
            self.tone.now = None;
        }
    }
}

fn unity(output: OutputId) -> [Gains; 1] {
    [Gains::from(&Send::to(output))]
}

/// In stereo, on the left and then on the right.
fn samples(rate: u32, ms: u32, gain: f32, layout: Layout) -> Vec<f32> {
    let frames = (u64::from(rate) * u64::from(ms) / 1000) as usize;
    let ramp = (rate as f32 * RAMP_SECS).max(1.0);
    // A whole number of cycles for each second, without losing precision.
    let phase = |frame: usize| (frame % rate.max(1) as usize) as f32 / rate.max(1) as f32;
    let tone = |frame: usize| {
        let edge = frame.min(frames - 1 - frame) as f32 / ramp;
        (TAU * HZ * phase(frame)).sin() * gain * edge.min(1.0)
    };
    let sides: &[[f32; 2]] = match layout {
        Layout::Mono => &[[1.0, 1.0]],
        Layout::Stereo => &[[1.0, 0.0], [0.0, 1.0]],
    };
    let one = |[left, right]: &[f32; 2]| {
        let (left, right) = (*left, *right);
        (0..frames).flat_map(move |frame| [tone(frame) * left, tone(frame) * right])
    };
    sides.iter().flat_map(one).collect()
}

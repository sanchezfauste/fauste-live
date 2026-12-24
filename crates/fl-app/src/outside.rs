//! What an engine that lives in a service of the system tells it, and hears
//! from it (N2, N4). Nobody waits for the other.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use fc_backends::{
    AudioBackend, Availability, BackendError, BackendId, DeviceId, DeviceInfo, OutputStream,
    Renderer, StreamConfig, StreamErrorKind, StreamErrorSink,
};
use fl_engine::director::State;
use fl_model::{Mode, Show};

use crate::host::is_active;
use crate::ui::view::full_name;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Seen {
    /// The device must stay awake and the service in place.
    pub active: bool,
    pub show: String,
    /// The cues that sound, one by line.
    pub sounding: String,
}

#[derive(Default)]
pub struct Outside {
    seen: Mutex<Seen>,
    taken: AtomicBool,
    gone: AtomicBool,
    /// Who hears of the last streams of the default device. The engine ignores
    /// what is said of one that it closed.
    streams: Mutex<Vec<Arc<dyn StreamErrorSink>>>,
}

impl Outside {
    pub fn seen(&self) -> Seen {
        self.seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Another application took the sound of the device.
    pub fn sound_taken(&self) {
        self.taken.store(true, Ordering::Release);
    }

    pub(crate) fn was_taken(&self) -> bool {
        self.taken.swap(false, Ordering::AcqRel)
    }

    /// What the system played through went away, and it would go on through
    /// another one. Until it is back, or the operator says so, the default
    /// device is lost (N7).
    pub fn set_gone(&self, gone: bool) {
        self.gone.store(gone, Ordering::Release);
        if gone {
            for stream in self.streams().drain(..) {
                stream.report(StreamErrorKind::DeviceLost);
            }
        }
    }

    fn streams(&self) -> std::sync::MutexGuard<'_, Vec<Arc<dyn StreamErrorSink>>> {
        self.streams.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The same audio systems, whose default device may be gone.
    pub(crate) fn around(
        self: &Arc<Self>,
        backends: Vec<Arc<dyn AudioBackend>>,
    ) -> Vec<Arc<dyn AudioBackend>> {
        let around = |inner| {
            Arc::new(Around {
                inner,
                outside: self.clone(),
            }) as Arc<dyn AudioBackend>
        };
        backends.into_iter().map(around).collect()
    }

    pub(crate) fn tell(&self, show: &Show, state: &State) {
        let voices = state.voices.iter().filter_map(|voice| show.cue(voice.cue));
        let seen = Seen {
            active: state.mode == Mode::Show || is_active(state),
            show: show.name.clone(),
            sounding: voices.map(full_name).collect::<Vec<_>>().join("\n"),
        };
        *self.seen.lock().unwrap_or_else(PoisonError::into_inner) = seen;
    }

    /// The engine ended.
    pub(crate) fn clear(&self) {
        *self.seen.lock().unwrap_or_else(PoisonError::into_inner) = Seen::default();
    }
}

/// One for each output of a show that has many, and those of before.
const KEPT: usize = 64;

struct Around {
    inner: Arc<dyn AudioBackend>,
    outside: Arc<Outside>,
}

impl AudioBackend for Around {
    fn id(&self) -> BackendId {
        self.inner.id()
    }

    fn availability(&self) -> Availability {
        self.inner.availability()
    }

    fn enumerate_devices(&self) -> Result<Vec<DeviceInfo>, BackendError> {
        self.inner.enumerate_devices()
    }

    fn default_device(&self) -> Option<DeviceId> {
        self.inner.default_device()
    }

    fn open_output(
        &self,
        device: &DeviceId,
        config: StreamConfig,
        renderer: Box<dyn Renderer>,
        errors: Arc<dyn StreamErrorSink>,
    ) -> Result<Box<dyn OutputStream>, BackendError> {
        if self.inner.default_device().as_ref() != Some(device) {
            return self.inner.open_output(device, config, renderer, errors);
        }
        {
            let mut streams = self.outside.streams();
            if streams.len() >= KEPT {
                streams.remove(0);
            }
            streams.push(errors.clone());
        }
        // After it is in the list, so that one that goes now is heard.
        if self.outside.gone.load(Ordering::Acquire) {
            return Err(BackendError::DeviceNotFound(device.clone()));
        }
        self.inner.open_output(device, config, renderer, errors)
    }
}

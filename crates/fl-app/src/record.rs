//! A device with no sound that writes what it plays to a file, for the tests
//! of the real processes. Only `FAUSTE_LIVE_BACKEND=record` chooses it.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use fc_backends::{
    AudioBackend, Availability, BackendError, BackendId, DeviceId, DeviceInfo, NullBackend,
    OutputStream, Renderer, StreamConfig, StreamErrorSink,
};
use rtrb::{Consumer, Producer, RingBuffer};

/// Seconds of sound that may wait for the disk.
const AHEAD: usize = 20;

/// The first channel of the first stream goes to `file`, as raw `f32`.
pub struct Record {
    file: PathBuf,
}

impl Record {
    pub fn new(file: PathBuf) -> Self {
        Self { file }
    }
}

impl AudioBackend for Record {
    fn id(&self) -> BackendId {
        BackendId("record".to_owned())
    }

    fn availability(&self) -> Availability {
        NullBackend.availability()
    }

    fn enumerate_devices(&self) -> Result<Vec<DeviceInfo>, BackendError> {
        NullBackend.enumerate_devices()
    }

    fn default_device(&self) -> Option<DeviceId> {
        NullBackend.default_device()
    }

    fn open_output(
        &self,
        device: &DeviceId,
        config: StreamConfig,
        inner: Box<dyn Renderer>,
        errors: Arc<dyn StreamErrorSink>,
    ) -> Result<Box<dyn OutputStream>, BackendError> {
        let failed = |error: std::io::Error| BackendError::Backend(error.to_string());
        let file = File::create_new(&self.file).map_err(failed)?;
        let (heard, played) = RingBuffer::new(config.sample_rate as usize * AHEAD);
        std::thread::Builder::new()
            .name("fl-record".to_owned())
            .spawn(move || {
                if let Err(error) = write(played, file) {
                    tracing::error!(%error, "the recording ends");
                }
            })
            .map_err(failed)?;
        NullBackend.open_output(device, config, Box::new(Tap { inner, heard }), errors)
    }
}

struct Tap {
    inner: Box<dyn Renderer>,
    heard: Producer<f32>,
}

impl Renderer for Tap {
    fn render(&mut self, out: &mut [f32], channels: usize) {
        self.inner.render(out, channels);
        for sample in out.iter().step_by(channels.max(1)) {
            // A disk that late leaves a hole, which the test sees.
            let _ = self.heard.push(*sample);
        }
    }
}

fn write(mut played: Consumer<f32>, file: File) -> std::io::Result<()> {
    let mut file = BufWriter::new(file);
    loop {
        let last = played.is_abandoned();
        while let Ok(sample) = played.pop() {
            file.write_all(&sample.to_le_bytes())?;
        }
        file.flush()?;
        if last {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

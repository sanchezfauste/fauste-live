//! The images of a video, read ahead of their time.

use std::io::Read;
use std::path::Path;
use std::process::Child;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use crossbeam_channel::{Receiver, TryRecvError, bounded};

use crate::tools::{self, ONLY_FILES};
use crate::{About, Size};

/// How many images wait for their time. One of 1080 lines takes 8 MB.
const AHEAD: usize = 6;

/// How long one without images waits for its reason.
const REASON: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub place: u64,
    /// RGBA, on black.
    pub pixels: Vec<u8>,
}

/// It ends its program when it is dropped.
pub struct Frames {
    child: Child,
    frames: Receiver<Frame>,
    why: Arc<Mutex<String>>,
    from: f64,
    rate: f64,
    ended: bool,
    threads: Vec<JoinHandle<()>>,
}

impl Frames {
    /// Reads a file from a moment.
    pub fn open(
        file: &Path,
        about: &About,
        from: f64,
        size: Size,
        fill: bool,
    ) -> Result<Self, String> {
        let tools = tools::find().ok_or("ffmpeg is not installed")?;
        let Size { width, height } = size;
        // Those of old cameras have pixels that are not square, or two halves
        // of an image in each one.
        let square = "yadif=deint=interlaced,scale=iw*sar:ih,setsar=1";
        let fit = if fill {
            format!(
                "scale={width}:{height}:force_original_aspect_ratio=increase,crop={width}:{height}"
            )
        } else {
            format!(
                "scale={width}:{height}:force_original_aspect_ratio=decrease,\
                 pad={width}:{height}:(ow-iw)/2:(oh-ih)/2"
            )
        };
        let mut child = tools::command(&tools.ffmpeg)
            .arg("-nostdin")
            .args(ONLY_FILES)
            .args(["-ss", &format!("{:.4}", from.max(0.0)), "-i"])
            .arg(tools::input(file))
            // The first that is no cover.
            .args(["-map", "0:V:0", "-an", "-sn", "-dn"])
            .args(["-vf", &format!("{square},{fit},format=rgba")])
            .args(["-r", &format!("{:.6}", about.rate), "-fps_mode", "cfr"])
            .args(["-f", "rawvideo", "-protocol_whitelist", "pipe", "pipe:1"])
            .spawn()
            .map_err(|error| format!("ffmpeg: {error}"))?;
        let (out, images) = bounded(AHEAD);
        let why = Arc::new(Mutex::new(String::new()));
        let mut threads = Vec::new();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let said = why.clone();
        let (told, reason) = bounded::<()>(1);
        let mut run = |name: &str, work: Box<dyn FnOnce() + Send>| {
            let thread = std::thread::Builder::new().name(name.to_owned());
            match thread.spawn(work) {
                Ok(thread) => {
                    threads.push(thread);
                    Ok(())
                }
                Err(error) => Err(error.to_string()),
            }
        };
        let bytes = size.bytes();
        let images_thread = run(
            "fl-frames",
            Box::new(move || {
                let Some(mut from) = stdout else { return };
                for place in 0.. {
                    let mut pixels = vec![0; bytes];
                    if from.read_exact(&mut pixels).is_err() {
                        // Its end is known when `out` goes: by then,
                        // `why` has to have the reason.
                        if place == 0 {
                            let _ = reason.recv_timeout(REASON);
                        }
                        return;
                    }
                    if out.send(Frame { place, pixels }).is_err() {
                        return;
                    }
                }
            }),
        );
        let why_thread = run(
            "fl-frames-why",
            Box::new(move || {
                let Some(from) = stderr else { return };
                let (mut first, mut rest) = (Vec::new(), std::io::sink());
                let mut from = from;
                let _ = from.by_ref().take(500).read_to_end(&mut first);
                let text = String::from_utf8_lossy(&first).trim().to_owned();
                *said.lock().unwrap_or_else(PoisonError::into_inner) = text;
                let _ = told.try_send(());
                // One that complains of every image must not stop for it.
                let _ = std::io::copy(&mut from, &mut rest);
            }),
        );
        let frames = Self {
            child,
            frames: images,
            why,
            from,
            rate: about.rate,
            ended: false,
            threads,
        };
        images_thread.and(why_thread)?;
        Ok(frames)
    }

    /// The next image, if it was read already.
    pub fn take(&mut self) -> Option<Frame> {
        match self.frames.try_recv() {
            Ok(frame) => Some(frame),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.ended = true;
                None
            }
        }
    }

    /// The moment of the file of an image.
    pub fn time_of(&self, place: u64) -> f64 {
        self.from + place as f64 / self.rate
    }

    /// Whether [`Self::take`] gave all of them.
    pub fn is_ended(&self) -> bool {
        self.ended
    }

    /// What `ffmpeg` complained of.
    pub fn why(&self) -> String {
        let why = self.why.lock();
        why.unwrap_or_else(PoisonError::into_inner).clone()
    }
}

impl Drop for Frames {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        // It may be waiting for room.
        let (_, nobody) = bounded(0);
        self.frames = nobody;
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

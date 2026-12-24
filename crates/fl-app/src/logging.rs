//! The log of each process: a file by day, written by a thread of its own so
//! that nobody waits for the disk (spec §9). Nothing is sent anywhere.

use std::path::Path;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::EnvFilter;

/// Days of each process that are kept.
const FILES: usize = 30;

/// `RUST_LOG` changes what is written. The log ends when the guard drops.
pub fn start(folder: &Path, process: &str) -> Option<WorkerGuard> {
    // The appender complains of a folder that is not there.
    let _ = std::fs::create_dir_all(folder);
    let file = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix(process)
        .filename_suffix("log")
        .max_log_files(FILES)
        .build(folder);
    let file = match file {
        Ok(file) => file,
        Err(error) => {
            eprintln!("there is no log: {error}");
            return None;
        }
    };
    let (writer, guard) = tracing_appender::non_blocking(file);
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,pulseaudio=warn,symphonia=warn"));
    let started = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(writer)
        .with_ansi(false)
        .try_init();
    if let Err(error) = started {
        eprintln!("there is no log: {error}");
    }
    log_panics();
    Some(guard)
}

fn log_panics() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let trace = std::backtrace::Backtrace::force_capture();
        tracing::error!("panic: {info}\n{trace}");
        before(info);
    }));
}

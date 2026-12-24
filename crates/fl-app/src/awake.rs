//! Keeps the computer from sleeping while there is a show (A1).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, unbounded};

/// The computer may sleep this long after nothing sounds, so that the silence
/// between two cues of a rehearsal changes nothing.
const CALM: Duration = Duration::from_secs(60);

/// What the system is asked for. It lasts until it is dropped.
#[cfg(not(target_os = "android"))]
type Held = Vec<keepawake::KeepAwake>;

pub struct Awake {
    wanted: Sender<bool>,
    last: bool,
    /// The system refused, and why.
    pub refused: Receiver<String>,
}

impl Awake {
    /// The system may take long to answer, so a thread asks it.
    pub fn spawn() -> std::io::Result<Self> {
        Self::with(hold, CALM)
    }

    fn with<T>(
        hold: impl Fn() -> Result<T, String> + Send + 'static,
        calm: Duration,
    ) -> std::io::Result<Self> {
        let (wanted, inbox) = unbounded();
        let (out, refused) = unbounded();
        std::thread::Builder::new()
            .name("fl-awake".to_owned())
            .spawn(move || attend(&inbox, &out, hold, calm))?;
        Ok(Self {
            wanted,
            last: false,
            refused,
        })
    }

    pub fn want(&mut self, wanted: bool) {
        if wanted != self.last {
            self.last = wanted;
            let _ = self.wanted.send(wanted);
        }
    }
}

fn attend<T>(
    inbox: &Receiver<bool>,
    refused: &Sender<String>,
    hold: impl Fn() -> Result<T, String>,
    calm: Duration,
) {
    let mut held = None;
    let mut wanted = false;
    loop {
        // With nothing to let go, it waits for as long as it takes.
        let next = if held.is_some() && !wanted {
            inbox.recv_timeout(calm)
        } else {
            inbox.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };
        match next {
            Ok(now) => wanted = now,
            Err(RecvTimeoutError::Timeout) => {
                let_go(held.take());
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => {
                let_go(held.take());
                return;
            }
        }
        if wanted && held.is_none() {
            let asked = catch_unwind(AssertUnwindSafe(&hold));
            match asked.unwrap_or_else(|_| Err("it failed".to_owned())) {
                Ok(new) => held = Some(new),
                Err(error) => {
                    tracing::warn!(error, "the computer may sleep");
                    let _ = refused.send(error);
                }
            }
        }
    }
}

/// The system may be gone, which must not end the thread.
fn let_go<T>(held: Option<T>) {
    let _ = catch_unwind(AssertUnwindSafe(|| drop(held)));
}

/// There the service that holds the engine does it (N2).
#[cfg(target_os = "android")]
fn hold() -> Result<(), String> {
    Ok(())
}

/// The sleep and the screen are asked for apart: one may be refused.
#[cfg(not(target_os = "android"))]
fn hold() -> Result<Held, String> {
    let ask = |screen: bool| {
        keepawake::Builder::default()
            .display(screen)
            .idle(!screen)
            .reason("a show is on")
            .app_name("Fauste Live")
            .app_reverse_domain("org.fauste.live")
            .create()
            .map_err(|error| error.to_string())
    };
    match (ask(false), ask(true)) {
        (Ok(sleep), Ok(screen)) => Ok(vec![sleep, screen]),
        (Ok(sleep), Err(error)) => {
            tracing::warn!(error, "the screen may turn off");
            Ok(vec![sleep])
        }
        // On some desktops, a screen that stays on keeps all awake.
        (Err(error), Ok(screen)) => {
            tracing::warn!(error, "only the screen is kept on");
            Ok(vec![screen])
        }
        (Err(error), Err(_)) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Instant;

    use super::*;

    struct Hold(Arc<AtomicU32>);

    impl Drop for Hold {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::SeqCst);
        }
    }

    fn until(held: &AtomicU32, n: u32) {
        let end = Instant::now() + Duration::from_secs(20);
        while held.load(Ordering::SeqCst) != n {
            assert!(Instant::now() < end, "never {n}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn counted(calm: Duration) -> (Awake, Arc<AtomicU32>) {
        let held = Arc::new(AtomicU32::new(0));
        let inside = held.clone();
        let hold = move || {
            inside.fetch_add(1, Ordering::SeqCst);
            Ok(Hold(inside.clone()))
        };
        (Awake::with(hold, calm).unwrap(), held)
    }

    #[test]
    fn a1_it_is_held_while_it_is_wanted_and_a_little_more() {
        let (mut awake, held) = counted(Duration::from_millis(50));
        awake.want(true);
        until(&held, 1);
        std::thread::sleep(Duration::from_millis(120));
        assert_eq!(held.load(Ordering::SeqCst), 1);
        awake.want(false);
        until(&held, 0);
        awake.want(true);
        until(&held, 1);
        drop(awake);
        until(&held, 0);
    }

    #[test]
    fn a1_a_short_silence_changes_nothing() {
        let (mut awake, held) = counted(Duration::from_secs(600));
        for wanted in [true, false, true, false] {
            awake.want(wanted);
        }
        until(&held, 1);
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!(held.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a1_a_system_that_refuses_or_fails_is_said() {
        let refuse = || -> Result<(), String> { Err("no".to_owned()) };
        let mut awake = Awake::with(refuse, CALM).unwrap();
        awake.want(true);
        let wait = Duration::from_secs(20);
        assert_eq!(awake.refused.recv_timeout(wait).unwrap(), "no");
        let fail = || -> Result<(), String> { std::panic::resume_unwind(Box::new(())) };
        let mut awake = Awake::with(fail, CALM).unwrap();
        awake.want(true);
        assert!(awake.refused.recv_timeout(wait).is_ok());
        // It is asked again the next time.
        awake.want(false);
        awake.want(true);
        assert!(awake.refused.recv_timeout(wait).is_ok());
    }
}

//! Starting the other process.

use std::fmt;
use std::io;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use fl_link::{Client, ConnectError, Kind, Refusal};
use fl_store::Paths;

/// How long an engine may take to listen.
const START: Duration = Duration::from_secs(20);
/// How long an engine may take to answer. It is longer than the most that it
/// gives to a frozen interface before it drops it.
const ANSWER: Duration = Duration::from_secs(70);

/// When there is no engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    /// The operator opens the application.
    Start,
    /// This interface had an engine. If that one was closed (P5) it stays
    /// closed; if it died (P6) another one starts.
    StartIfItDied,
}

/// Why there is no connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// Another interface is open. It was brought to the front (P4).
    AlreadyOpen,
    Other(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyOpen => f.write_str("refused: another interface is already open"),
            Self::Other(why) => f.write_str(why),
        }
    }
}

/// Connects to the engine of this user, and starts one if none runs (P1).
/// `None`: the application was closed. `opens`: a show to be opened (S8).
pub fn connect(
    paths: &Paths,
    missing: Missing,
    kind: Kind,
    opens: Option<&Path>,
    wake: impl Fn() + Clone + Send + 'static,
) -> Result<Option<Client>, Failure> {
    let until = Instant::now() + START;
    let mut engine: Option<Child> = None;
    loop {
        match Client::connect_with(
            &paths.data,
            ANSWER,
            kind,
            opens.map(Path::to_owned),
            wake.clone(),
        ) {
            Ok(client) => return Ok(Some(client)),
            // The token is that of the engine before: the new one is about to
            // write its own.
            Err(ConnectError::NotRunning | ConnectError::Refused(Refusal::Token)) => {}
            Err(ConnectError::Refused(Refusal::AlreadyOpen)) => return Err(Failure::AlreadyOpen),
            Err(error) => return Err(Failure::Other(error.to_string())),
        }
        // An engine that closes removes its endpoint. One that dies cannot.
        let closed = !fl_link::endpoint_file(&paths.data).exists();
        if missing == Missing::StartIfItDied && engine.is_none() && closed {
            return Ok(None);
        }
        if Instant::now() > until {
            let why = "the engine does not start: its log says why";
            return Err(Failure::Other(why.to_owned()));
        }
        // One that ended may have met another that was closing.
        let ended = match &mut engine {
            Some(engine) => !matches!(engine.try_wait(), Ok(None)),
            None => true,
        };
        // On Android the system starts the service of the engine, also when it
        // falls (N1).
        if ended && cfg!(not(target_os = "android")) {
            let started = process(&["engine"]).and_then(|mut command| command.spawn());
            engine = Some(started.map_err(|error| Failure::Other(format!("no engine: {error}")))?);
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}

/// The file of this program. On Linux an update may have replaced it, and
/// the two processes must be the same version: this path is the program that
/// runs, even when its file is gone.
fn program() -> io::Result<std::path::PathBuf> {
    if cfg!(target_os = "linux") {
        Ok("/proc/self/exe".into())
    } else {
        std::env::current_exe()
    }
}

/// This program again, on its own: what ends one process, such as the key
/// that interrupts a terminal, does not reach the other.
pub fn process(args: &[&str]) -> io::Result<Command> {
    let mut command = Command::new(program()?);
    // The name that the lists of processes show.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::arg0(&mut command, std::env::current_exe()?);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    {
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::os::windows::process::CommandExt::creation_flags(
            &mut command,
            CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW,
        );
    }
    Ok(command)
}

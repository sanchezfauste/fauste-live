//! The real processes (spec §3.2), on a device with no sound card.
#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use fl_link::{Client, Kind, LinkNotice, ToEngine, ToInterface};
use fl_model::Mode;
use fl_store::Session;

/// No machine needs this long.
const LONG: Duration = Duration::from_secs(40);

struct Home {
    dir: tempfile::TempDir,
    /// Whether what is played is written to [`Home::recording`].
    records: bool,
    program: PathBuf,
}

/// An interface of the test, with what it prints.
struct Console {
    child: Child,
    lines: Receiver<String>,
}

fn kill(pid: u32) {
    let pid = pid.to_string();
    let mut command = if cfg!(windows) {
        let mut command = Command::new("taskkill");
        command.args(["/F", "/PID", &pid]);
        command
    } else {
        let mut command = Command::new("kill");
        command.args(["-KILL", &pid]);
        command
    };
    command.output().unwrap();
}

fn wait<T>(what: &str, mut find: impl FnMut() -> Option<T>) -> T {
    let limit = Instant::now() + LONG;
    loop {
        if let Some(found) = find() {
            return found;
        }
        assert!(Instant::now() < limit, "it does not happen: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

impl Home {
    fn new() -> Self {
        Self::with_config("{}")
    }

    fn with_config(config: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("config")).unwrap();
        fs::write(dir.path().join("config/config.json"), config).unwrap();
        Self {
            dir,
            records: false,
            program: env!("CARGO_BIN_EXE_fauste-live").into(),
        }
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(&self.program);
        command
            .args(args)
            .env("FAUSTE_LIVE_HOME", self.path())
            .env(
                "FAUSTE_LIVE_BACKEND",
                if self.records { "record" } else { "null" },
            )
            .env("FAUSTE_LIVE_RECORD", self.path().join("played"))
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command
    }

    fn console(&self) -> Console {
        self.console_with(&["console"])
    }

    fn console_with(&self, args: &[&str]) -> Console {
        let mut command = self.command(args);
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        // A process that another test starts holds, for an instant, a program
        // that was just copied.
        let mut child = wait("the program", || match command.spawn() {
            Err(error) if error.kind() == std::io::ErrorKind::ExecutableFileBusy => None,
            started => Some(started.unwrap()),
        });
        let out = BufReader::new(child.stdout.take().unwrap());
        let (send, lines) = channel();
        std::thread::spawn(move || {
            for line in out.lines().map_while(Result::ok) {
                let _ = send.send(line);
            }
        });
        Console { child, lines }
    }

    /// A silent file, at the rate of the device: without optimisations a
    /// conversion takes long.
    fn sound(&self, name: &str, secs: u32) -> PathBuf {
        let path = self.path().join(name);
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        for _ in 0..secs * 48_000 {
            writer.write_sample(0_i16).unwrap();
        }
        writer.finalize().unwrap();
        path
    }

    /// A stereo file whose samples count, from 1 and again every 20 000.
    fn counting(&self, name: &str, frames: u32) -> PathBuf {
        let path = self.path().join(name);
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        for frame in 0..frames {
            let value = (frame % 20_000) as i16 + 1;
            writer.write_sample(value).unwrap();
            writer.write_sample(value).unwrap();
        }
        writer.finalize().unwrap();
        path
    }

    /// The numbers of [`Home::counting`] that were played, from the first.
    fn played(&self) -> Vec<u32> {
        let bytes = fs::read(self.path().join("played")).unwrap();
        let (samples, _) = bytes.as_chunks::<4>();
        let numbers = samples
            .iter()
            .map(|sample| (f32::from_le_bytes(*sample) * 32_768.0).round() as u32);
        numbers.skip_while(|number| *number == 0).collect()
    }

    fn log(&self, process: &str) -> String {
        let files = fs::read_dir(self.path().join("logs"));
        let mut paths: Vec<_> = files
            .into_iter()
            .flatten()
            .map(|file| file.unwrap().path())
            .filter(|path| {
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with(process)
            })
            .collect();
        paths.sort();
        let read = |path: &PathBuf| fs::read_to_string(path).unwrap();
        paths.iter().map(read).collect()
    }

    /// What the engine would find if it died now.
    fn session(&self) -> Session {
        let file = fs::read(self.path().join("data/session.json")).unwrap_or_default();
        serde_json::from_slice(&file).unwrap_or_default()
    }

    /// The processes that the engine started, in order.
    fn restarted(&self) -> Vec<u32> {
        let log = self.log("engine");
        let of_line = |line: &str| {
            let (_, pid) = line.split_once("is started again pid=")?;
            pid.trim().parse().ok()
        };
        log.lines().filter_map(of_line).collect()
    }

    /// Closes the application, whatever interfaces there are.
    fn close(&self) {
        let limit = Instant::now() + LONG;
        while !self.engine_is_gone() && Instant::now() < limit {
            let data = self.path().join("data");
            let connected = Client::connect(&data, Duration::from_secs(10), Kind::Text, || {});
            let Ok(mut client) = connected else {
                // Another one is open: those that the engine started.
                self.restarted().into_iter().for_each(kill);
                std::thread::sleep(Duration::from_millis(20));
                continue;
            };
            client.send(ToEngine::Close { stop: true });
            while client.is_connected() && Instant::now() < limit {
                client.poll();
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }

    /// The engine that runs, by the endpoint that it leaves in its folder.
    fn engine_is_gone(&self) -> bool {
        !self.path().join("data/engine.json").exists()
    }
}

/// Nothing of a test outlives it.
impl Drop for Home {
    fn drop(&mut self) {
        if std::thread::panicking() {
            for process in ["engine", "console"] {
                let log = self.log(process);
                let lines: Vec<_> = log.lines().collect();
                let last = lines.len().saturating_sub(15);
                eprintln!("{process}:\n{}", lines[last..].join("\n"));
            }
        }
        self.close();
    }
}

impl Drop for Console {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Console {
    fn say(&self, line: &str) {
        writeln!(self.child.stdin.as_ref().unwrap(), "{line}").unwrap();
    }

    /// Reads until a line has every one of `parts`.
    fn hear(&self, parts: &[&str]) -> String {
        let limit = Instant::now() + LONG;
        let mut heard = Vec::new();
        loop {
            let left = limit.saturating_duration_since(Instant::now());
            let line = self.lines.recv_timeout(left);
            let line = line.unwrap_or_else(|_| panic!("no {parts:?} in {heard:#?}"));
            if parts.iter().all(|part| line.contains(part)) {
                return line;
            }
            heard.push(line);
        }
    }

    /// Asks until the state has every one of `parts`.
    fn until(&self, parts: &[&str]) -> String {
        wait(&format!("{parts:?}"), || {
            self.say("status");
            let line = self.hear(&["state "]);
            parts.iter().all(|part| line.contains(part)).then_some(line)
        })
    }

    /// Adds a cue and waits until the standby one can sound.
    fn add(&self, file: &Path) {
        self.say(&format!("add {}", file.display()));
        self.hear(&["show", "cues="]);
        self.until(&["media=Some(Ready)"]);
    }

    /// Where the only voice is, in seconds.
    fn position(&self) -> f64 {
        while self.lines.try_recv().is_ok() {}
        self.say("status");
        position(&self.hear(&["sounding=[", "@"]))
    }

    fn ends(mut self) {
        wait("the interface ends", || self.child.try_wait().unwrap());
    }
}

fn position(line: &str) -> f64 {
    let (_, after) = line.split_once('@').unwrap();
    after.split('"').next().unwrap().parse().unwrap()
}

#[test]
fn p1_the_engine_starts_by_itself_and_only_once() {
    let home = Home::new();
    let first = home.console();
    first.hear(&["show", "cues=0"]);
    // Another engine leaves at once.
    let mut second = home.command(&["engine"]).spawn().unwrap();
    assert!(wait("it leaves", || second.try_wait().unwrap()).success());
    // And another interface brings the first one to the front.
    let other = home.console();
    first.hear(&["Raise"]);
    other.ends();
    assert_eq!(home.log("engine").matches("the engine starts").count(), 1);
}

#[test]
fn p1_two_that_start_at_once_share_one_engine() {
    let home = Home::new();
    let both = [home.console(), home.console()];
    wait("one of them", || {
        both.iter().find_map(|c| {
            c.lines
                .try_iter()
                .any(|line| line.starts_with("show"))
                .then_some(())
        })
    });
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(home.log("engine").matches("the engine starts").count(), 1);
}

#[test]
fn p2_a_second_interface_sees_the_same_show() {
    let home = Home::new();
    let first = home.console();
    first.hear(&["show"]);
    first.add(&home.sound("a.wav", 20));
    first.say("go");
    first.hear(&["sounding=[\""]);
    first.say("leave");
    first.ends();
    // It said goodbye: the engine does not miss it.
    std::thread::sleep(Duration::from_millis(400));
    assert!(home.restarted().is_empty());
    let second = home.console();
    second.hear(&["show", "cues=1"]);
    second.hear(&["standby=None", "sounding=[\""]);
    second.say("undo");
    second.hear(&["CueSounding"]);
}

#[test]
fn p3_a_killed_interface_is_started_again_and_the_sound_goes_on() {
    let home = Home::new();
    let mut first = home.console();
    first.hear(&["show"]);
    first.add(&home.sound("a.wav", 30));
    first.say("go");
    first.hear(&["sounding=[\""]);
    std::thread::sleep(Duration::from_millis(300));
    let before = first.position();
    let at = Instant::now();
    first.child.kill().unwrap();
    // The new one writes in its log where the sound is.
    let after = wait("a new interface", || {
        let log = home.log("console");
        let (_, of_new) = log
            .split_once("connected")
            .unwrap()
            .1
            .split_once("connected")?;
        let last = of_new.lines().rfind(|line| line.contains('@'))?;
        Some(position(last)).filter(|after| *after >= before)
    });
    assert!(before > 0.0 && after - before <= at.elapsed().as_secs_f64() + 1.0);
    // The engine writes it a little after the new one starts.
    wait("the log", || (!home.restarted().is_empty()).then_some(()));
    assert_eq!(home.restarted().len(), 1);
    assert_eq!(
        home.log("engine").matches("starts voice=").count(),
        1,
        "one GO"
    );
    assert!(!home.log("engine").contains("arrives late"));
}

/// The recording has every sample once, whatever happened to the interface.
#[test]
fn p3_the_sound_is_whole_when_interfaces_fall() {
    const FRAMES: u32 = 48_000 * 6;
    let mut home = Home::new();
    home.records = true;
    let mut first = home.console();
    first.hear(&["show"]);
    first.add(&home.counting("a.wav", FRAMES));
    first.say("go");
    first.hear(&["sounding=[\""]);
    first.child.kill().unwrap();
    let second = wait("a new interface", || home.restarted().first().copied());
    kill(second);
    wait("another one", || {
        (home.restarted().len() == 2).then_some(())
    });
    let played = wait("the end of the file", || {
        let played = home.played();
        (played.len() > FRAMES as usize + 4800).then_some(played)
    });
    let (sound, after) = played.split_at(FRAMES as usize);
    let wrong = (0..FRAMES).find(|frame| sound[*frame as usize] != frame % 20_000 + 1);
    assert_eq!(wrong, None, "every sample once and in order");
    assert!(after.iter().all(|number| *number == 0), "and only once");
}

/// A package that is updated takes the file of the program away.
#[cfg(target_os = "linux")]
#[test]
fn p3_the_interface_returns_after_the_program_is_replaced() {
    let mut home = Home::new();
    let program = home.path().join("fauste-live");
    fs::copy(env!("CARGO_BIN_EXE_fauste-live"), &program).unwrap();
    home.program = program.clone();
    let mut first = home.console();
    first.hear(&["show"]);
    fs::remove_file(&program).unwrap();
    fs::write(&program, "another version").unwrap();
    first.child.kill().unwrap();
    wait("a new interface", || {
        (home.log("engine").matches("is connected").count() == 2).then_some(())
    });
}

#[test]
fn p3_an_interface_that_keeps_falling_is_not_started_for_ever() {
    let home = Home::with_config(r#"{ "interface": { "max_restarts": 2 } }"#);
    let mut first = home.console();
    first.hear(&["show"]);
    first.child.kill().unwrap();
    for n in 1..=2 {
        let pid = wait("a new one", || home.restarted().get(n - 1).copied());
        // Even before it connects.
        kill(pid);
    }
    wait("it gives up", || {
        home.log("engine").contains("keeps falling").then_some(())
    });
    assert_eq!(home.restarted().len(), 2);
    // By hand it always connects.
    home.console().hear(&["show"]);
}

#[cfg(unix)]
#[test]
fn p4_a_frozen_interface_is_replaced_and_the_sound_goes_on() {
    let home = Home::with_config(r#"{ "interface": { "unresponsive_ms": 500 } }"#);
    let first = home.console();
    first.hear(&["show"]);
    first.add(&home.sound("a.wav", 30));
    first.say("go");
    first.hear(&["sounding=[\""]);
    let before = first.position();
    let signal = |name: &str| {
        let pid = first.child.id().to_string();
        Command::new("kill").args([name, &pid]).status().unwrap();
    };
    signal("-STOP");
    first.say("panic");
    let second = home.console();
    second.hear(&["show", "cues=1"]);
    assert!(second.position() > before);
    // It wakes up, and what it had to say comes too late.
    signal("-CONT");
    first.hear(&["bye Replaced"]);
    let then = second.position();
    std::thread::sleep(Duration::from_millis(100));
    wait("the sound goes on", || {
        (second.position() > then).then_some(())
    });
}

#[test]
fn p5_closing_while_it_sounds_asks() {
    let home = Home::new();
    let console = home.console();
    console.hear(&["show"]);
    console.add(&home.sound("a.wav", 30));
    console.say("go");
    console.hear(&["sounding=[\""]);
    console.say("close");
    console.hear(&["ConfirmClose"]);
    let before = console.position();
    std::thread::sleep(Duration::from_millis(50));
    wait("the sound goes on", || {
        (console.position() > before).then_some(())
    });
    console.say("close!");
    console.hear(&["bye Closed"]);
    console.ends();
    assert!(home.engine_is_gone());
}

#[test]
fn p5_closing_saves() {
    // Nothing is written until the end.
    let home = Home::with_config(r#"{ "store": { "save_debounce_ms": 60000 } }"#);
    let console = home.console();
    console.hear(&["show"]);
    console.add(&home.sound("a.wav", 1));
    let file = home.path().join("my show.fshow");
    console.say(&format!("save {}", file.display()));
    console.hear(&["show", "my show"]);
    console.say(&format!("add {}", home.sound("b.wav", 1).display()));
    console.hear(&["show", "cues=2"]);
    // Opening it again does not lose what was not written yet.
    console.say(&format!("open {}", file.display()));
    console.hear(&["show", "cues=2"]);
    console.say("close");
    console.hear(&["bye Closed"]);
    assert!(fs::read_to_string(&file).unwrap().contains("\"b.wav\""));
    home.console().hear(&["show", "cues=2", "my show"]);
}

#[test]
fn s8_a_show_starts_the_application_and_does_not_stop_what_sounds() {
    let home = Home::new();
    let first = home.console();
    first.hear(&["show"]);
    first.add(&home.sound("a.wav", 30));
    for name in ["one", "two"] {
        let file = home.path().join(format!("{name}.fshow"));
        first.say(&format!("save {}", file.display()));
        first.hear(&["show", name]);
    }
    first.say("close");
    first.hear(&["bye Closed"]);
    first.ends();
    wait("it ends", || home.engine_is_gone().then_some(()));
    let with = |name: &str| {
        let file = home.path().join(format!("{name}.fshow"));
        home.console_with(&["console", file.to_str().unwrap()])
    };
    // The last session had the other one.
    let window = with("one");
    window.hear(&["show", "one.fshow", "cues=1"]);
    with("two").ends();
    window.hear(&["show", "two.fshow", "cues=1"]);
    window.until(&["media=Some(Ready)"]);
    window.say("go");
    window.until(&["sounding=[", "@"]);
    let before = window.position();
    with("one").ends();
    window.hear(&["StillSounding"]);
    wait("the sound goes on", || {
        (window.position() > before).then_some(())
    });
}

#[test]
fn p5_an_interface_on_its_way_does_not_bring_the_engine_back() {
    let home = Home::new();
    let mut engine = home.command(&["engine"]).spawn().unwrap();
    wait("it listens", || (!home.engine_is_gone()).then_some(()));
    let mut first = home.console();
    first.hear(&["show"]);
    first.child.kill().unwrap();
    wait("a new one", || home.restarted().first().copied());
    home.close();
    assert!(engine.wait().unwrap().success());
    std::thread::sleep(Duration::from_millis(500));
    assert!(home.engine_is_gone(), "nobody started another");
}

/// Closing removes the endpoint. An interface that the engine had started, and
/// that comes late, must not open the application again.
#[test]
fn p5_an_interface_that_comes_late_starts_nothing() {
    let home = Home::new();
    let mut late = home.command(&["console", "--restarted"]).spawn().unwrap();
    let ended = wait("it ends", || late.try_wait().unwrap());
    assert!(ended.success());
    assert!(home.engine_is_gone());
    assert_eq!(home.log("engine"), "", "no engine");
}

#[test]
fn p6_an_interface_on_its_way_when_the_engine_dies_starts_another() {
    let home = Home::new();
    let mut engine = home.command(&["engine"]).spawn().unwrap();
    wait("it listens", || (!home.engine_is_gone()).then_some(()));
    engine.kill().unwrap();
    engine.wait().unwrap();
    let mut late = home.command(&["console", "--restarted"]).spawn().unwrap();
    wait("another engine", || {
        home.log("console").contains("connected").then_some(())
    });
    late.kill().unwrap();
    late.wait().unwrap();
}

/// The socket of an engine that is dying may still take a connection, and
/// drop it.
#[cfg(unix)]
#[test]
fn p6_an_engine_that_dies_while_it_is_called_is_replaced() {
    let home = Home::new();
    let data = home.path().join("data");
    fs::create_dir(&data).unwrap();
    let socket = data.join("engine.sock");
    let dying = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    let endpoint = format!(r#"{{ "address": {socket:?}, "token": "old" }}"#);
    fs::write(data.join("engine.json"), endpoint).unwrap();
    let console = home.console();
    drop(dying.accept().unwrap());
    drop(dying);
    console.hear(&["show"]);
}

/// A new engine listens in the place of the one that died before it can say
/// its new token.
#[test]
fn p6_the_token_of_the_engine_before_is_not_the_end() {
    let home = Home::new();
    let mut engine = home.command(&["engine"]).spawn().unwrap();
    wait("it listens", || (!home.engine_is_gone()).then_some(()));
    let file = home.path().join("data/engine.json");
    let good = wait("whole", || {
        let text = fs::read_to_string(&file).ok()?;
        serde_json::from_str::<serde_json::Value>(&text).ok()
    });
    let mut old = good.clone();
    old["token"] = "old".into();
    fs::write(&file, old.to_string()).unwrap();
    let console = home.console();
    wait("it is refused", || {
        home.log("engine")
            .contains("an interface was refused")
            .then_some(())
    });
    fs::write(&file, good.to_string()).unwrap();
    console.hear(&["show"]);
    console.say("close");
    engine.wait().unwrap();
}

#[test]
fn p6_after_the_engine_dies_the_show_is_as_it_was_and_silent() {
    let home = Home::with_config(r#"{ "store": { "save_debounce_ms": 0 } }"#);
    // This engine is a child of the test, which can kill it.
    let mut engine = home.command(&["engine"]).spawn().unwrap();
    wait("it listens", || (!home.engine_is_gone()).then_some(()));
    let console = home.console();
    console.hear(&["show"]);
    for name in ["a.wav", "b.wav", "c.wav"] {
        console.say(&format!("add {}", home.sound(name, 30).display()));
    }
    console.hear(&["show", "cues=3"]);
    console.until(&["media=Some(Ready)"]);
    console.say("go");
    let state = console.hear(&["sounding=[\""]);
    let standby = state.split_whitespace().nth(1).unwrap().to_owned();
    // Another thread writes it: the engine does not wait for the disk.
    wait("the show and the session in their files", || {
        let files = fs::read_dir(home.path().join("data/drafts")).ok()?;
        let mut shows = files.filter_map(|file| fs::read_to_string(file.ok()?.path()).ok());
        let show = shows.any(|show| show.contains("c.wav"));
        let session = format!("standby={:?}", home.session().standby.map(|id| id.0));
        (show && session == standby).then_some(())
    });
    engine.kill().unwrap();
    engine.wait().unwrap();
    console.hear(&["the engine ended"]);
    console.hear(&["show", "cues=3"]);
    console.say("status");
    console.hear(&[&standby, "sounding=[]"]);
    std::thread::sleep(Duration::from_millis(300));
    console.say("status");
    console.hear(&[&standby, "sounding=[]"]);
}

/// An operator who insists on GO must not start the show again.
#[test]
fn p6_an_engine_that_dies_in_the_last_cue_comes_back_at_the_end() {
    let home = Home::new();
    let mut engine = home.command(&["engine"]).spawn().unwrap();
    wait("it listens", || (!home.engine_is_gone()).then_some(()));
    let console = home.console();
    console.hear(&["show"]);
    console.add(&home.sound("a.wav", 30));
    console.say("go");
    console.hear(&["standby=None", "sounding=[\""]);
    // In a show it comes back in Show, where only GO plays (R32).
    console.say("mode show");
    console.hear(&["mode=Show"]);
    wait("the session in its file", || {
        let session = home.session();
        (session.standby.is_none() && session.mode == Mode::Show).then_some(())
    });
    engine.kill().unwrap();
    engine.wait().unwrap();
    console.hear(&["show", "cues=1"]);
    console.say("status");
    console.hear(&["standby=None", "mode=Show"]);
    console.say("go");
    console.hear(&["EndOfList"]);
    // Nor is another show opened by mistake (R51).
    console.say("new Other");
    console.hear(&["Locked"]);
    console.say("mode rehearsal");
    console.hear(&["mode=Rehearsal"]);
    console.say("new Other");
    console.hear(&["show", "cues=0"]);
}

#[test]
fn a_show_that_cannot_be_opened_leaves_the_one_before() {
    let home = Home::new();
    let console = home.console();
    console.hear(&["show"]);
    console.add(&home.sound("a.wav", 1));
    let bad = home.path().join("bad");
    fs::write(&bad, "nothing").unwrap();
    console.say(&format!("open {}", bad.display()));
    console.hear(&["NotOpened", "Damaged"]);
    console.say("status");
    console.hear(&["media=Some(Ready)"]);
    console.say("new Other");
    console.hear(&["show \"Other\" cues=0"]);
}

/// A folder that stops taking files does not stop the show (S4).
#[cfg(unix)]
#[test]
fn s4_a_folder_that_becomes_read_only_is_told_and_go_sounds() {
    use std::os::unix::fs::PermissionsExt;
    let home = Home::new();
    let folder = home.path().join("usb");
    fs::create_dir(&folder).unwrap();
    let allow = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).unwrap();
    let console = home.console();
    console.hear(&["show"]);
    console.add(&home.sound("a.wav", 30));
    let show = folder.join("show.fshow");
    console.say(&format!("save {}", show.display()));
    wait("the show", || show.exists().then_some(()));
    allow(0o555);
    console.say("scene Second");
    let told = console.hear(&["Save(Failed"]);
    assert!(told.contains("copy: Some("), "{told}");
    console.say("go");
    console.hear(&["sounding=[\""]);
    allow(0o755);
    // It is tried again by itself.
    wait("the scene in the file", || {
        let text = fs::read_to_string(&show).unwrap_or_default();
        text.contains("Second").then_some(())
    });
}

#[test]
fn the_configuration_is_saved_and_applied() {
    let home = Home::new();
    let console = home.console();
    console.hear(&["show"]);
    console.add(&home.sound("a.wav", 2));
    console.add(&home.sound("b.wav", 2));
    wait("the length", || {
        let log = home.log("console");
        log.contains("file cue=2 secs=2.0").then_some(())
    });
    // Two GOs so close are one, until the interval is 0.
    console.say("go");
    console.say("go");
    console.hear(&["TooSoon"]);
    console.say("interval 0");
    console.hear(&["config", "interval=0"]);
    console.say("go");
    console.hear(&["sounding=[\"2\", \"3\"]"]);
    // Another thread writes it: the engine does not wait for the disk.
    wait("the configuration in its file", || {
        let saved = fs::read_to_string(home.path().join("config/config.json")).unwrap_or_default();
        saved.contains("\"min_interval_ms\": 0").then_some(())
    });
}

/// A message of OSC with no arguments.
fn osc(address: &str) -> Vec<u8> {
    let mut bytes = address.as_bytes().to_vec();
    bytes.resize(address.len() / 4 * 4 + 4, 0);
    bytes.extend(b",\0\0\0");
    bytes
}

#[test]
fn r61_osc_fires_the_show_also_without_a_window() {
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port();
    drop(socket);
    let config = format!(r#"{{ "control": {{ "osc": true, "osc_port": {port} }} }}"#);
    let home = Home::with_config(&config);
    let first = home.console();
    first.hear(&["show"]);
    first.add(&home.sound("a.wav", 30));
    first.say("leave");
    first.ends();
    wait("the port", || {
        home.log("engine").contains("OSC is heard").then_some(())
    });
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let send = |address: &str| {
        let _ = socket.send_to(&osc(address), ("127.0.0.1", port));
    };
    send("/fauste/panel/7");
    send("/fauste/go");
    // R5 holds for it: these two are one.
    send("/fauste/go");
    wait("it starts", || {
        home.log("engine").contains("starts voice=").then_some(())
    });
    let second = home.console();
    second.hear(&["sounding=[\""]);
    assert_eq!(home.log("engine").matches("starts voice=").count(), 1);
    send("/fauste/panic");
    second.until(&["sounding=[]"]);
}

#[test]
fn r66_another_device_controls_the_show_also_without_a_window() {
    use fl_link::remote::{Code, RemoteClient};
    let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port();
    drop(socket);
    let config = format!(r#"{{ "remote": {{ "on": true, "port": {port} }} }}"#);
    let home = Home::with_config(&config);
    let first = home.console();
    first.hear(&["show"]);
    first.add(&home.sound("a.wav", 30));
    first.say("leave");
    first.ends();
    let code = Code::of(&home.path().join("data")).unwrap();
    let enter = || RemoteClient::connect("127.0.0.1", port, &code, "Phone", || {});
    let mut phone = wait("the port", || enter().ok());
    // The notice that it is there is for the operator of the computer.
    let about_it =
        |message: &ToInterface| matches!(message, ToInterface::Notice(LinkNotice::Device { .. }));
    let mut state = None;
    let mut show = None;
    let mut see = |phone: &mut RemoteClient| {
        for message in phone.poll() {
            assert!(!about_it(&message));
            match message {
                ToInterface::State(new) => state = Some(new),
                ToInterface::Show(new) => show = Some(new),
                _ => {}
            }
        }
        (state.clone(), show.clone())
    };
    // It sees the show, and cannot change it.
    let seen = wait("the show", || see(&mut phone).1);
    assert_eq!(seen.show.cues.len(), 1);
    let now = Instant::now;
    phone.order(fl_model::Command::SetMode(fl_model::Mode::Show), now());
    phone.order(fl_model::Command::Undo, now());
    // A GO that was pressed long ago does nothing, and it is told.
    let old = now().checked_sub(Duration::from_secs(5)).unwrap();
    phone.order(fl_model::Command::Go { repeat: false }, old);
    wait("it is told", || {
        phone
            .poll()
            .contains(&ToInterface::Notice(LinkNotice::TooLate))
            .then_some(())
    });
    assert_eq!(home.log("engine").matches("starts voice=").count(), 0);
    phone.order(fl_model::Command::Go { repeat: false }, now());
    let voices = |state: &fl_engine::director::State| state.voices.len();
    let sounds = wait("it sounds", || {
        see(&mut phone).0.filter(|state| voices(state) == 1)
    });
    assert_eq!(sounds.mode, fl_model::Mode::Rehearsal);
    // The sound does not depend on it.
    drop(phone);
    wait("it is gone", || {
        home.log("engine")
            .contains("a device is gone")
            .then_some(())
    });
    let mut phone = enter().unwrap();
    // A stop is done however late it is.
    let sounding = wait("it still sounds", || see(&mut phone).0);
    assert_eq!(voices(&sounding), 1);
    phone.order(fl_model::Command::Panic, old);
    wait("silence", || {
        see(&mut phone).0.filter(|state| voices(state) == 0)
    });
    assert_eq!(home.log("engine").matches("starts voice=").count(), 1);
    assert!(!home.log("engine").contains(&code.to_string()));
}

#[test]
fn r34_a_cue_is_played_and_moved_through_the_link() {
    let home = Home::new();
    let console = home.console();
    console.hear(&["show"]);
    console.add(&home.sound("a.wav", 30));
    console.say("status");
    let state = console.hear(&["standby=Some("]);
    let id = state.split("standby=Some(").nth(1).unwrap();
    let id = id.split(')').next().unwrap().to_owned();
    console.say(&format!("play {id}"));
    console.hear(&["standby=Some(", "sounding=[\""]);
    console.say(&format!("seek {id} 20"));
    wait("it is there", || (console.position() >= 20.0).then_some(()));
    assert!(console.position() < 28.0);
}

#[test]
fn i1_the_show_leaves_a_report_even_if_the_engine_dies() {
    let home = Home::new();
    let config = home.path().join("config");
    fs::create_dir_all(&config).unwrap();
    let english = r#"{"interface":{"language":"en-US"}}"#;
    fs::write(config.join("config.json"), english).unwrap();
    let mut engine = home.command(&["engine"]).spawn().unwrap();
    wait("it listens", || (!home.engine_is_gone()).then_some(()));
    let console = home.console();
    console.hear(&["show"]);
    console.add(&home.sound("rain.wav", 30));
    console.say("go");
    console.hear(&["sounding=[\""]);
    console.say("mode show");
    console.hear(&["mode=Show"]);
    console.say("panic");
    console.hear(&["sounding=[]"]);
    // Not too soon after the first one.
    std::thread::sleep(Duration::from_millis(600));
    console.say("go");
    console.hear(&["EndOfList"]);
    let reports = || -> Vec<String> {
        let files = fs::read_dir(home.path().join("data/reports"));
        let files = files.into_iter().flatten().map(|file| file.unwrap().path());
        files
            .map(|file| fs::read_to_string(file).unwrap())
            .collect()
    };
    let written = wait("the last GO is written", || {
        reports().pop().filter(|text| text.lines().count() >= 6)
    });
    engine.kill().unwrap();
    engine.wait().unwrap();
    // What was before Show is not of the show.
    let rows: Vec<&str> = written.lines().collect();
    assert!(rows[1].contains("Show mode starts"), "{written}");
    assert!(rows[2].contains("STOP NOW"), "{written}");
    assert!(
        rows[3].contains("Ends,") && rows[3].contains("rain"),
        "{written}"
    );
    assert!(rows[4].contains("GO"), "{written}");
    assert!(rows[5].contains("The list has ended"), "{written}");
    assert!(rows[1..].iter().all(|row| row.as_bytes()[2] == b':'));
}

/// A show with a message for each name, saved as the application does.
fn show_with_messages(home: &Home, to: &[&str]) -> PathBuf {
    use fl_model::{CueKind, Message, MessageCue, NewCue, Show};
    let mut show = Show::new("Lights");
    let message = Message::Osc {
        address: "/cue/go".into(),
        arguments: "7".into(),
    };
    for to in to {
        let (to, message) = ((*to).to_owned(), message.clone());
        let kind = CueKind::Message(MessageCue { to, message });
        show.push(NewCue::new("Blackout", kind));
    }
    let file = home.path().join("lights.fshow");
    fl_store::save_show(&file, &fl_store::ShowDoc::new(show), 0).unwrap();
    file
}

#[test]
fn r128_a_go_reaches_another_device_and_a_failure_is_told() {
    let desk = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    desk.set_read_timeout(Some(LONG)).unwrap();
    let port = desk.local_addr().unwrap().port();
    let config = format!(
        r#"{{ "control": {{ "destinations": [
            {{ "name": "Desk", "address": {{ "osc": {{ "host": "127.0.0.1", "port": {port} }} }} }}
        ] }} }}"#
    );
    let home = Home::with_config(&config);
    let file = show_with_messages(&home, &["Desk", "Nobody"]);
    let console = home.console();
    console.hear(&["show"]);
    console.say(&format!("open {}", file.display()));
    console.hear(&["show", "Lights"]);
    console.say("go");
    let mut datagram = [0; 64];
    let (read, _) = desk.recv_from(&mut datagram).unwrap();
    assert_eq!(&datagram[..read], b"/cue/go\0,i\0\0\0\0\0\x07");
    std::thread::sleep(Duration::from_millis(600));
    console.say("go");
    console.hear(&["NotSent", "Nobody", "Unknown"]);
}

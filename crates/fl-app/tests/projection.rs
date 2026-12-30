//! The process that projects, on a virtual screen: what is seen, by its
//! pixels. It needs `Xvfb`, and `ffmpeg` for the videos.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::collections::VecDeque;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use fl_app::projector::{Order, Thing, ToProjector, Told, What};
use fl_app::ui::media::kind_of;
use fl_engine::director::Playing;
use fl_link::frame;
use fl_link::{Client, Kind, ToEngine, ToInterface};
use fl_model::{Command as Do, Edit, Fit, KeysConfig, NewCue, Place, ScreenRef};

const WIDTH: usize = 320;
const HEIGHT: usize = 180;
/// More than enough for a slow computer.
const LONG: Duration = Duration::from_secs(30);

/// A virtual screen, whose pixels are in a file.
struct Screen {
    server: Child,
    name: String,
    folder: tempfile::TempDir,
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
    }
}

fn needs(what: &str) {
    let is_needed = std::env::var_os("FAUSTE_LIVE_NEEDS_SCREEN").is_some();
    assert!(!is_needed, "{what} is not here");
}

impl Screen {
    fn start() -> Option<Self> {
        let folder = tempfile::tempdir().unwrap();
        let mut server = Command::new("Xvfb")
            .args(["-displayfd", "1", "-nolisten", "tcp", "-screen", "0"])
            .arg(format!("{WIDTH}x{HEIGHT}x24"))
            .arg("-fbdir")
            .arg(folder.path())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .inspect_err(|_| needs("Xvfb"))
            .ok()?;
        let mut line = String::new();
        let out = server.stdout.take().unwrap();
        std::io::BufRead::read_line(&mut BufReader::new(out), &mut line).unwrap();
        Some(Self {
            server,
            name: format!(":{}", line.trim()),
            folder,
        })
    }

    /// Red, green and blue of a point.
    fn at(&self, x: usize, y: usize) -> [u8; 3] {
        let all = std::fs::read(self.folder.path().join("Xvfb_screen0")).unwrap();
        let field = |n: usize| {
            let bytes = all[n * 4..n * 4 + 4].try_into().unwrap();
            u32::from_be_bytes(bytes) as usize
        };
        // Of an XWD file: its header, its colours, and its lines.
        let start = field(0) + field(19) * 12;
        let pixel = start + y * field(12) + x * 4;
        [all[pixel + 2], all[pixel + 1], all[pixel]]
    }

    #[track_caller]
    fn waits_for(&self, x: usize, y: usize, colour: [u8; 3]) {
        let until = Instant::now() + LONG;
        loop {
            let now = self.at(x, y);
            if is_like(now, colour) {
                return;
            }
            assert!(Instant::now() < until, "{now:?} is not {colour:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

fn is_like(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 25)
}

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const BLACK: [u8; 3] = [0, 0, 0];
const WHITE: [u8; 3] = [255, 255, 255];

struct Projection {
    child: Child,
    input: Option<ChildStdin>,
    told: Receiver<Told>,
    _home: tempfile::TempDir,
}

impl Drop for Projection {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Projection {
    fn on(screen: &Screen) -> Self {
        let home = tempfile::tempdir().unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_fauste-live"))
            .arg("projection")
            .env("DISPLAY", &screen.name)
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET")
            .env("LIBGL_ALWAYS_SOFTWARE", "1")
            .env("HOME", home.path())
            .env("XDG_DATA_HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path())
            .env("XDG_STATE_HOME", home.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut out = child.stdout.take().unwrap();
        let (tell, told) = channel();
        std::thread::spawn(move || {
            while let Ok(message) = frame::read::<Told>(&mut out) {
                if tell.send(message).is_err() {
                    return;
                }
            }
        });
        Self {
            input: child.stdin.take(),
            child,
            told,
            _home: home,
        }
    }

    fn send(&mut self, order: &Order) {
        let message = ToProjector::Order(Box::new(order.clone()));
        frame::write(self.input.as_mut().unwrap(), &message).unwrap();
    }

    #[track_caller]
    fn tells<T>(&self, wanted: impl Fn(Told) -> Option<T>) -> T {
        let until = Instant::now() + LONG;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            let told = self.told.recv_timeout(left).unwrap();
            if let Some(found) = wanted(told) {
                return found;
            }
        }
    }

    fn ends_within(&mut self, most: Duration) -> bool {
        let until = Instant::now() + most;
        while Instant::now() < until {
            if self.child.try_wait().unwrap().is_some() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    }
}

fn whole_screen(name: &str) -> Place {
    Place::Screen(ScreenRef {
        name: name.into(),
        x: 0,
        y: 0,
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
}

fn order(serial: u64, shown: Option<Thing>) -> Order {
    Order {
        place: whole_screen("screen"),
        max_height: 1080,
        keys: KeysConfig::default(),
        serial,
        fade_ms: 0,
        shown,
        next: Vec::new(),
    }
}

fn thing(file: &Path, what: What) -> Thing {
    Thing {
        file: file.into(),
        text: None,
        fit: Fit::Whole,
        stamp: None,
        what,
    }
}

/// Of one colour, half as wide as the screen.
fn picture(folder: &Path, name: &str, colour: [u8; 3]) -> PathBuf {
    let file = folder.join(name);
    let [r, g, b] = colour;
    let pixels: Vec<u8> = [r, g, b].repeat(90 * 90);
    let image = image::RgbImage::from_raw(90, 90, pixels).unwrap();
    image.save(&file).unwrap();
    file
}

/// Two seconds: one red and one blue.
fn video(folder: &Path) -> Option<PathBuf> {
    let Some(tools) = fl_video::find() else {
        needs("ffmpeg");
        return None;
    };
    let file = folder.join("two.mp4");
    let graph = "color=red:s=320x180:r=25:d=1[a];color=blue:s=320x180:r=25:d=1[b];[a][b]concat";
    let made = Command::new(tools.ffmpeg)
        .args(["-v", "error", "-f", "lavfi", "-i", graph])
        .args(["-c:v", "mpeg4", "-q:v", "2"])
        .arg(&file)
        .status();
    assert!(made.unwrap().success());
    Some(file)
}

fn playing(secs: f64, paused: bool) -> What {
    What::Video(Playing {
        secs,
        paused,
        looped: None,
    })
}

#[test]
fn r114_pictures_and_black_are_on_the_screen() {
    let Some(screen) = Screen::start() else {
        return;
    };
    let folder = tempfile::tempdir().unwrap();
    let green = picture(folder.path(), "green.png", GREEN);
    let white = picture(folder.path(), "white.png", WHITE);
    let mut projection = Projection::on(&screen);
    projection.send(&order(1, Some(thing(&green, What::Picture))));
    screen.waits_for(160, 90, GREEN);
    // It is not as wide as the screen: black at its sides.
    assert_eq!(screen.at(10, 90), BLACK);
    let status = projection.tells(|told| match told {
        Told::Alive(status) => Some(status),
        _ => None,
    });
    assert!(status.on && !status.lost);
    let fill = Thing {
        fit: Fit::Fill,
        ..thing(&white, What::Picture)
    };
    projection.send(&order(2, Some(fill)));
    screen.waits_for(160, 90, WHITE);
    assert!(is_like(screen.at(3, 3), WHITE) && is_like(screen.at(316, 176), WHITE));
    // A fade goes through what is in the middle.
    let slow = Order {
        fade_ms: 2000,
        ..order(3, None)
    };
    projection.send(&slow);
    screen.waits_for(160, 90, [128, 128, 128]);
    screen.waits_for(160, 90, BLACK);
}

impl Screen {
    /// The rows and the columns where there is something white.
    fn seen(&self) -> Option<[usize; 4]> {
        let white = |x: usize, y: usize| is_like(self.at(x, y), WHITE);
        let places = (0..HEIGHT).flat_map(|y| (0..WIDTH).map(move |x| (x, y)));
        places
            .filter(|(x, y)| white(*x, *y))
            .fold(None, |all: Option<[usize; 4]>, (x, y)| {
                let [left, right, top, bottom] = all.unwrap_or([x, x, y, y]);
                Some([left.min(x), right.max(x), top.min(y), bottom.max(y)])
            })
    }
}

#[test]
fn r146_a_text_is_on_the_screen_and_always_whole() {
    let Some(screen) = Screen::start() else {
        return;
    };
    let text = |text: &str, size, place| Thing {
        text: Some(fl_model::ScreenText {
            text: text.into(),
            size,
            place,
        }),
        ..thing(Path::new(""), What::Picture)
    };
    let mut projection = Projection::on(&screen);
    let one = text("Here", 20, fl_model::TextPlace::Middle);
    projection.send(&order(1, Some(one)));
    let [left, right, top, bottom] = wait("the text", || {
        // An image may be read while it is drawn.
        screen.seen().filter(|[.., top, bottom]| bottom - top > 20)
    });
    // In the middle, and of its size.
    assert!((left + right).abs_diff(WIDTH) < 12, "{left} {right}");
    assert!((top + bottom).abs_diff(HEIGHT) < 24, "{top} {bottom}");
    assert!(bottom - top < 40, "{top} {bottom}");
    // Many words of a size that does not fit are smaller, and none is cut.
    let long = "They have been waiting for the snow since the first night. ".repeat(4);
    projection.send(&order(
        2,
        Some(text(&long, 50, fl_model::TextPlace::Bottom)),
    ));
    let [left, right, top, bottom] = wait("the long one", || {
        screen.seen().filter(|[left, right, ..]| right - left > 200)
    });
    assert!(left >= 14 && right <= WIDTH - 14, "{left} {right}");
    assert!(top >= 7 && bottom <= HEIGHT - 7, "{top} {bottom}");
    // Letters that no font has, or none, end nothing.
    projection.send(&order(
        3,
        Some(text("\u{10ffff}\n\n", 50, fl_model::TextPlace::Top)),
    ));
    projection.send(&order(4, Some(text("  ", 50, fl_model::TextPlace::Top))));
    projection.send(&order(5, None));
    wait("black", || screen.seen().is_none().then_some(()));
}

#[test]
fn r116_a_video_follows_the_sound() {
    let Some(screen) = Screen::start() else {
        return;
    };
    let folder = tempfile::tempdir().unwrap();
    let Some(file) = video(folder.path()) else {
        return;
    };
    let mut projection = Projection::on(&screen);
    projection.send(&order(1, Some(thing(&file, playing(0.2, true)))));
    screen.waits_for(160, 90, RED);
    // The sound waits, and so does the picture.
    std::thread::sleep(Duration::from_millis(1200));
    assert!(is_like(screen.at(160, 90), RED));
    // Then both go on.
    projection.send(&order(1, Some(thing(&file, playing(0.2, false)))));
    screen.waits_for(160, 90, BLUE);
    // The operator goes back.
    projection.send(&order(1, Some(thing(&file, playing(0.4, true)))));
    screen.waits_for(160, 90, RED);
    projection.send(&order(1, Some(thing(&file, What::Last))));
    screen.waits_for(160, 90, BLUE);
    projection.send(&order(2, None));
    screen.waits_for(160, 90, BLACK);
}

#[test]
fn r118_a_loop_goes_back_without_a_gap() {
    let Some(screen) = Screen::start() else {
        return;
    };
    let folder = tempfile::tempdir().unwrap();
    let Some(file) = video(folder.path()) else {
        return;
    };
    let mut projection = Projection::on(&screen);
    let looped = What::Video(Playing {
        secs: 0.6,
        paused: false,
        looped: Some((0.6, 1.4)),
    });
    // Nobody corrects it: it goes back by itself.
    projection.send(&order(1, Some(thing(&file, looped))));
    screen.waits_for(160, 90, RED);
    let start = Instant::now();
    let (mut turns, mut last) = (0, true);
    while start.elapsed() < Duration::from_millis(4200) {
        let now = screen.at(160, 90);
        assert!(is_like(now, RED) || is_like(now, BLUE), "{now:?}");
        let is_red = is_like(now, RED);
        turns += usize::from(is_red != last);
        last = is_red;
        std::thread::sleep(Duration::from_millis(5));
    }
    // Each pass of 0.8 s changes twice.
    assert!((8..=12).contains(&turns), "{turns}");
}

#[test]
fn r120_what_was_there_stays_when_the_next_one_cannot_be_seen() {
    let Some(screen) = Screen::start() else {
        return;
    };
    let folder = tempfile::tempdir().unwrap();
    let green = picture(folder.path(), "green.png", GREEN);
    let bad = folder.path().join("bad.png");
    std::fs::write(&bad, b"this is no picture").unwrap();
    let mut projection = Projection::on(&screen);
    projection.send(&order(1, Some(thing(&green, What::Picture))));
    screen.waits_for(160, 90, GREEN);
    projection.send(&order(2, Some(thing(&bad, What::Picture))));
    let failed = projection.tells(|told| match told {
        Told::Failed { file, .. } => Some(file),
        _ => None,
    });
    assert_eq!(failed, bad);
    assert!(is_like(screen.at(160, 90), GREEN));
}

#[test]
fn r124_nothing_is_projected_on_another_screen() {
    let Some(screen) = Screen::start() else {
        return;
    };
    let folder = tempfile::tempdir().unwrap();
    let white = picture(folder.path(), "white.png", WHITE);
    let mut projection = Projection::on(&screen);
    let away = Order {
        place: whole_screen("the one of the hall"),
        ..order(1, Some(thing(&white, What::Picture)))
    };
    projection.send(&away);
    // Not even for an instant, while its window opens.
    let mut is_lost = false;
    let until = Instant::now() + LONG;
    let mut after = None;
    while after.is_none_or(|end| Instant::now() < end) {
        assert!(!is_like(screen.at(160, 90), WHITE));
        assert!(Instant::now() < until, "it says nothing");
        while let Ok(told) = projection.told.try_recv() {
            is_lost |= matches!(told, Told::Alive(status) if status.lost);
        }
        if is_lost && after.is_none() {
            after = Some(Instant::now() + Duration::from_millis(500));
        }
    }
    // It goes on telling, so it would see the screen come back.
    for _ in 0..3 {
        projection.tells(|told| matches!(told, Told::Alive(_)).then_some(()));
        assert!(!is_like(screen.at(160, 90), WHITE));
    }
}

#[test]
fn r125_the_picture_stays_for_a_while_when_the_engine_falls() {
    let Some(screen) = Screen::start() else {
        return;
    };
    let folder = tempfile::tempdir().unwrap();
    let green = picture(folder.path(), "green.png", GREEN);
    let mut projection = Projection::on(&screen);
    projection.send(&order(1, Some(thing(&green, What::Picture))));
    screen.waits_for(160, 90, GREEN);
    projection.input = None;
    assert!(!projection.ends_within(Duration::from_secs(3)));
    assert!(is_like(screen.at(160, 90), GREEN));
    assert!(projection.ends_within(LONG), "but not for ever");
    // When the engine says so, it is at once.
    let mut projection = Projection::on(&screen);
    projection.send(&order(1, Some(thing(&green, What::Picture))));
    screen.waits_for(160, 90, GREEN);
    frame::write(projection.input.as_mut().unwrap(), &ToProjector::Close).unwrap();
    assert!(projection.ends_within(Duration::from_secs(5)));
}

/// The engine, with an interface of the test.
struct Show {
    home: tempfile::TempDir,
    display: String,
    engine: Child,
    link: Option<Client>,
    /// What it said and was not looked at yet.
    said: VecDeque<ToInterface>,
}

impl Drop for Show {
    fn drop(&mut self) {
        let logs = std::fs::read_dir(self.home.path().join("logs"));
        for log in logs.into_iter().flatten().flatten() {
            if std::thread::panicking() {
                let text = std::fs::read_to_string(log.path()).unwrap_or_default();
                eprintln!("{}:\n{text}", log.path().display());
            }
        }
        let _ = self.engine.kill();
        let _ = self.engine.wait();
    }
}

fn wait<T>(what: &str, mut find: impl FnMut() -> Option<T>) -> T {
    let until = Instant::now() + LONG;
    loop {
        if let Some(found) = find() {
            return found;
        }
        assert!(Instant::now() < until, "it does not happen: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

impl Show {
    fn on(screen: &Screen) -> Self {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir(home.path().join("config")).unwrap();
        let place = serde_json::to_value(whole_screen("screen")).unwrap();
        let config = serde_json::json!({ "projection": { "place": place } });
        let file = home.path().join("config/config.json");
        std::fs::write(file, config.to_string()).unwrap();
        let mut show = Self {
            engine: Self::engine(home.path(), &screen.name),
            display: screen.name.clone(),
            link: None,
            said: VecDeque::new(),
            home,
        };
        show.connect();
        show
    }

    fn engine(home: &Path, display: &str) -> Child {
        Command::new(env!("CARGO_BIN_EXE_fauste-live"))
            .arg("engine")
            .env("FAUSTE_LIVE_HOME", home)
            .env("FAUSTE_LIVE_BACKEND", "null")
            .env("DISPLAY", display)
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET")
            .env("LIBGL_ALWAYS_SOFTWARE", "1")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap()
    }

    fn connect(&mut self) {
        let data = self.home.path().join("data");
        self.link = Some(wait("the engine", || {
            Client::connect(&data, Duration::from_secs(10), Kind::Text, || {}).ok()
        }));
        // It answers before its show is open.
        let is_show = |message| matches!(message, ToInterface::Show(_)).then_some(());
        self.hears("the show", is_show);
    }

    fn command(&mut self, command: Do) {
        let link = self.link.as_mut().unwrap();
        link.send(ToEngine::command(command, Instant::now()));
    }

    /// Waits until the engine says something like this.
    fn hears<T>(&mut self, what: &str, mut find: impl FnMut(ToInterface) -> Option<T>) -> T {
        let link = self.link.as_mut().unwrap();
        let said = &mut self.said;
        wait(what, || {
            said.extend(link.poll());
            while let Some(message) = said.pop_front() {
                if let Some(found) = find(message) {
                    return Some(found);
                }
            }
            None
        })
    }

    /// The numbers of the processes that project.
    fn projections(&self) -> Vec<String> {
        let children = format!("/proc/{0}/task/{0}/children", self.engine.id());
        let children = std::fs::read_to_string(children).unwrap_or_default();
        let is_one = |pid: &&str| {
            let line = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
            String::from_utf8_lossy(&line).contains("projection")
        };
        let pids = children.split_whitespace().filter(is_one);
        pids.map(str::to_owned).collect()
    }
}

#[test]
fn r125_the_projection_returns_with_its_picture_when_it_falls() {
    let Some(screen) = Screen::start() else {
        return;
    };
    let folder = tempfile::tempdir().unwrap();
    let green = picture(folder.path(), "green.png", GREEN);
    let mut show = Show::on(&screen);
    let empty = fl_model::Show::new("");
    show.command(Do::Edit(Edit::AddCue {
        index: 0,
        cue: NewCue::new("", kind_of(green, &empty)),
    }));
    show.command(Do::Go { repeat: false });
    screen.waits_for(160, 90, GREEN);
    let [first] = show.projections().try_into().unwrap();
    let kill = |pid: &str| {
        let killed = Command::new("kill").args(["-KILL", pid]).status();
        assert!(killed.unwrap().success());
    };
    kill(&first);
    screen.waits_for(160, 90, BLACK);
    screen.waits_for(160, 90, GREEN);
    assert_ne!(show.projections(), [first]);
    // Now the engine. Its picture is there until the next one covers it, and
    // the show goes on where it was (R121).
    let data = show.home.path().join("data");
    wait("all is saved", || {
        let session = std::fs::read_to_string(data.join("session.json")).ok()?;
        let session: serde_json::Value = serde_json::from_str(&session).ok()?;
        let file = std::fs::read_to_string(session["show"].as_str()?).ok()?;
        (session["still"].is_number() && file.contains("green.png")).then_some(())
    });
    kill(&show.engine.id().to_string());
    show.engine.wait().unwrap();
    std::thread::sleep(Duration::from_millis(300));
    assert!(is_like(screen.at(160, 90), GREEN));
    show.engine = Show::engine(show.home.path(), &show.display);
    show.connect();
    show.hears("its picture is back", |message| match message {
        ToInterface::State(state) => state.screen.shown.clone(),
        _ => None,
    });
    wait("a new projection", || {
        (!show.projections().is_empty()).then_some(())
    });
    let start = Instant::now();
    let mut dark = Duration::ZERO;
    let mut last = start;
    while start.elapsed() < Duration::from_secs(12) {
        std::thread::sleep(Duration::from_millis(5));
        let now = Instant::now();
        if !is_like(screen.at(160, 90), GREEN) {
            dark += now - last;
        }
        last = now;
    }
    // The system shows a new window in black for some images.
    assert!(dark < Duration::from_millis(500), "it is lost for {dark:?}");
    show.command(Do::Black);
    screen.waits_for(160, 90, BLACK);
    // The end of the application takes the projection with it.
    let [last] = show.projections().try_into().unwrap();
    show.link
        .as_mut()
        .unwrap()
        .send(ToEngine::Close { stop: true });
    wait("the engine ends", || show.engine.try_wait().unwrap());
    wait("the projection ends", || {
        (!Path::new(&format!("/proc/{last}")).exists()).then_some(())
    });
}

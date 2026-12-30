//! The window: joins the screen to the engine and to the desktop. Nothing
//! that may take long happens on its thread (U4).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, unbounded};
use egui::{UserAttentionType, ViewportCommand};
use fc_decode::priority::{Priority, set_current};
use fl_engine::whole::{Whole, read_whole};
use fl_link::remote::{Computer, RemoteClient, RemoteError};
use fl_link::{Client, Kind, LinkNotice, ToEngine, ToInterface, asked};
use fl_model::{CueId, RemoteConfig, Show};
use fl_store::{
    CopyError, EXTENSION as SHOW, Paths, Portable, Shelved, ShowDoc, delete_show, file_name,
    load_audio_folder, save_audio_folder, save_portable, shelf,
};

use super::media::media_files;
use super::screen::{Place, Request, Screen};
use super::system::{System, Wanted};
use super::theme;
use super::view::Link;
use crate::launch::{self, Failure, Missing};
use crate::logging;
use crate::remotes::device_name;
use crate::shapes::{Loud, Measure, Shapes, measure};

/// How long an engine may take to be there before the window opens without it.
const FIRST: Duration = Duration::from_secs(2);
/// An engine that does not answer in this time does not stop the window from
/// closing.
const CLOSE: Duration = Duration::from_secs(3);

/// How often a lost computer is looked for.
const AGAIN: Duration = Duration::from_secs(1);

/// How often the progress of a copy is told.
const TOLD: Duration = Duration::from_millis(100);

type Connected = Result<Option<Client>, Failure>;

/// What another thread did.
enum Done {
    Connected(Connected),
    Add(Vec<PathBuf>, Place),
    File(CueId, PathBuf),
    Open(PathBuf),
    SaveAs(PathBuf),
    Whole(PathBuf, Result<Whole, String>),
    Measured(Measure, Result<Loud, String>),
    AllMeasured,
    /// All were read, or it was stopped.
    AllWhole,
    /// The folder where the show goes with its media.
    CopyTo(PathBuf),
    Copying(u64, u64),
    Copied(Result<Portable, CopyError>),
    /// Another computer was reached, or not.
    Reached(Computer, Result<RemoteClient, RemoteError>),
    /// A folder was shown.
    Shown,
    /// Those that the application keeps, and which one is open.
    Shows(Vec<Shelved>, Option<PathBuf>),
    /// What was chosen is of no use, and why.
    Refused(String),
    /// A dialog was closed without an answer.
    Nothing,
}

/// Another computer that this device controls (R70). It has a screen of its
/// own, and that of this device waits under it with its engine.
struct Other {
    place: Computer,
    screen: Screen,
    client: Option<RemoteClient>,
    /// It is being reached.
    reaching: bool,
    /// When it is tried again.
    again: Option<Instant>,
}

/// Wakes the window up, once there is one.
#[derive(Clone, Default)]
struct Waker(Arc<OnceLock<egui::Context>>);

impl Waker {
    fn wake(&self) {
        if let Some(ctx) = self.0.get() {
            ctx.request_repaint();
        }
    }
}

/// `restarted`: the engine started it. `opens`: a show to be opened (S8).
#[cfg(not(target_os = "android"))]
pub fn run(paths: &Paths, restarted: bool, opens: Option<PathBuf>) -> Result<(), String> {
    let icon = include_bytes!("../../../../packaging/icons/fauste-live-256.png");
    let mut viewport = egui::ViewportBuilder::default()
        .with_app_id("com.sanchezfauste.FausteLive")
        .with_title("Fauste Live")
        .with_inner_size([1440.0, 860.0])
        .with_min_inner_size([960.0, 620.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(icon) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        event_loop_builder: event_loop(),
        persist_window: true,
        persistence_path: Some(paths.data.join("window.ron")),
        ..Default::default()
    };
    let program = std::env::current_exe().ok();
    let notices = program.and_then(|program| super::about::find_notices(&program));
    let system = Arc::new(super::system::Desktop);
    run_on(paths, system, options, notices, restarted, opens)
}

/// `notices`: those of the libraries.
pub fn run_on(
    paths: &Paths,
    system: Arc<dyn System>,
    mut options: eframe::NativeOptions,
    notices: Option<PathBuf>,
    restarted: bool,
    opens: Option<PathBuf>,
) -> Result<(), String> {
    let _log = logging::start(&paths.logs, "window");
    let (done, results) = unbounded();
    let waker = Waker::default();
    let shapes = {
        let waker = waker.clone();
        Shapes::spawn(paths.analysis(), move || waker.wake())
    };
    let shapes = shapes
        .inspect_err(|error| tracing::error!(%error, "nothing is analysed"))
        .ok();
    let mut window = Window {
        paths: paths.clone(),
        system,
        screen: Screen::new(),
        client: None,
        other: None,
        waker,
        done,
        results,
        dialog: false,
        shapes,
        readings: Arc::default(),
        copies: Arc::default(),
        measures: Arc::default(),
        closing: Closing::default(),
        drawn: false,
    };
    window.screen.library_notices = notices;
    window.screen.touch = window.system.is_touched();
    window.screen.keeps_shows = paths.has_shelf();
    // The device goes on as it was: controlling another one.
    if let Some(place) = Computer::load(&paths.data) {
        window.screen.remember(&place);
        if place.active {
            let screen = window.screen_of(&place.address);
            window.other = Some(Other {
                place,
                screen,
                client: None,
                reaching: false,
                again: None,
            });
        }
    }
    let missing = match restarted {
        true => Missing::StartIfItDied,
        false => Missing::Start,
    };
    window.connect(missing, opens);
    // Another window may be open, which comes to the front (P4): then this
    // one is never seen.
    let mut first = window.results.recv_timeout(FIRST).ok();
    match first.take() {
        Some(Done::Connected(Ok(None) | Err(Failure::AlreadyOpen))) => return Ok(()),
        Some(Done::Connected(connected)) => window.connected(connected),
        Some(_) | None => {}
    }

    // Drawing never waits for the screen, so that a key is attended to at
    // once. The window only draws when something changes.
    options.glow_options.vsync = false;
    let result = eframe::run_native(
        "fauste-live",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            if window.screen.touch {
                theme::for_fingers(&cc.egui_ctx);
            }
            let _ = window.waker.0.set(cc.egui_ctx.clone());
            Ok(Box::new(window))
        }),
    );
    result.map_err(|error| format!("the window does not open: {error}"))
}

/// Files that are dropped on the window arrive only through X11.
#[cfg(target_os = "linux")]
pub(crate) fn event_loop() -> Option<eframe::EventLoopBuilderHook> {
    let x11 = std::env::var_os("DISPLAY").is_some_and(|display| !display.is_empty());
    x11.then(|| -> eframe::EventLoopBuilderHook {
        Box::new(|builder| {
            winit::platform::x11::EventLoopBuilderExtX11::with_x11(builder);
        })
    })
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
pub(crate) fn event_loop() -> Option<eframe::EventLoopBuilderHook> {
    None
}

/// Whether the window may close (P5).
#[derive(Debug, Default)]
struct Closing {
    /// When the engine was asked.
    asked: Option<Instant>,
    /// Everything ended.
    ended: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Step {
    /// The window closes.
    Close,
    /// The engine is asked, and the window waits.
    Ask,
}

impl Closing {
    /// The operator closes the window.
    fn wanted(&mut self, connected: bool, now: Instant) -> Step {
        let deaf = self.asked.is_some_and(|at| now - at > CLOSE);
        if self.ended || !connected || deaf {
            self.ended = true;
            return Step::Close;
        }
        self.asked.get_or_insert(now);
        Step::Ask
    }

    /// The engine answered, so it is not deaf.
    fn answered(&mut self) {
        self.asked = None;
    }
}

struct Window {
    paths: Paths,
    system: Arc<dyn System>,
    screen: Screen,
    client: Option<Client>,
    other: Option<Other>,
    waker: Waker,
    done: Sender<Done>,
    results: Receiver<Done>,
    /// Whether a dialog of the system is open.
    dialog: bool,
    /// `None`: there is no thread for it, and the show goes on without.
    shapes: Option<Shapes>,
    /// How many copies with media were asked for or stopped.
    copies: Arc<AtomicU64>,
    /// How many times the cues were going to be measured, or were stopped.
    measures: Arc<AtomicU64>,
    /// How many times the reading of whole files was asked for or stopped.
    readings: Arc<AtomicU64>,
    closing: Closing,
    /// Whether it has been seen.
    drawn: bool,
}

/// A window that could not open leaves no engine behind, unless it sounds.
impl Drop for Window {
    fn drop(&mut self) {
        if !self.drawn && !self.closing.ended && !std::thread::panicking() {
            self.send(ToEngine::Close { stop: false });
        }
    }
}

impl Window {
    /// Does something slow on a thread of its own.
    fn away(&self, name: &str, work: impl FnOnce() -> Done + Send + 'static) {
        let (done, waker) = (self.done.clone(), self.waker.clone());
        let work = move || {
            let _ = done.send(work());
            waker.wake();
        };
        let thread = std::thread::Builder::new().name(name.to_owned());
        if let Err(error) = thread.spawn(work) {
            tracing::error!(%error, name, "no thread");
            let _ = self.done.send(Done::Nothing);
        }
    }

    fn connect(&self, missing: Missing, opens: Option<PathBuf>) {
        let (paths, waker) = (self.paths.clone(), self.waker.clone());
        self.away("fl-connect", move || {
            let wake = move || waker.wake();
            Done::Connected(launch::connect(
                &paths,
                missing,
                Kind::Window,
                opens.as_deref(),
                wake,
            ))
        });
    }

    fn connected(&mut self, connected: Connected) {
        match connected {
            Ok(Some(client)) => {
                tracing::info!("connected");
                client.send(ToEngine::Devices);
                self.client = Some(client);
                self.screen.set_link(Link::Ready);
            }
            // The application was closed, or another window took this place.
            Ok(None) | Err(Failure::AlreadyOpen) => self.closing.ended = true,
            Err(Failure::Other(error)) => {
                tracing::error!(error, "no engine");
                self.screen.set_link(Link::Failed(error));
            }
        }
    }

    /// Takes all that has arrived.
    fn attend(&mut self, ctx: &egui::Context) {
        while let Ok(done) = self.results.try_recv() {
            let of_dialog = !matches!(
                done,
                Done::Connected(_)
                    | Done::Whole(..)
                    | Done::Measured(..)
                    | Done::AllMeasured
                    | Done::AllWhole
                    | Done::Copying(..)
                    | Done::Copied(_)
                    | Done::Shown
                    | Done::Reached(..)
                    | Done::Shows(..)
            );
            if of_dialog {
                self.dialog = false;
            }
            match done {
                Done::Connected(connected) => self.connected(connected),
                Done::Add(files, place) => self.screen.add_files(files, place),
                Done::File(cue, file) => self.screen.set_file(cue, file),
                Done::Open(path) => self.send(ToEngine::Open(path)),
                Done::SaveAs(path) => self.send(ToEngine::SaveAs(path)),
                Done::Whole(file, whole) => self.screen.set_whole(&file, whole),
                Done::Measured(what, loud) => self.screen.set_measured(what, loud),
                Done::AllMeasured => self.screen.end_measuring(),
                Done::AllWhole => self.screen.end_reading(),
                Done::CopyTo(folder) => self.copy_to(folder),
                Done::Copying(done, total) => self.screen.set_copying(done, total),
                Done::Copied(end) => self.screen.end_copying(end),
                Done::Shows(shows, open) => self.screen.set_shows(shows, open),
                Done::Refused(why) => {
                    tracing::warn!(why, "what was chosen is of no use");
                    let notice = LinkNotice::Refused(why);
                    let now = ctx.input(|i| i.time);
                    self.screen.receive(ToInterface::Notice(notice), now);
                }
                Done::Reached(place, reached) => self.reached(place, reached),
                Done::Shown | Done::Nothing => {}
            }
        }
        for (subject, shape) in self
            .shapes
            .iter()
            .flat_map(|shapes| shapes.found.try_iter())
        {
            self.screen.set_shape(subject, shape);
        }
        let now = ctx.input(|i| i.time);
        let Some(client) = &mut self.client else {
            return;
        };
        let messages = client.poll();
        let connected = client.is_connected();
        for message in messages {
            match &message {
                ToInterface::Bye(bye) => {
                    tracing::info!(?bye, "the window closes");
                    self.closing.ended = true;
                }
                ToInterface::Raise => {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                    let attention = UserAttentionType::Informational;
                    ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(attention));
                }
                ToInterface::ConfirmClose => self.closing.answered(),
                ToInterface::Notice(LinkNotice::Engine(
                    fl_engine::director::EngineNotice::DeviceLost { .. }
                    | fl_engine::director::EngineNotice::DeviceBack { .. },
                )) => self.send(ToEngine::Devices),
                _ => {}
            }
            self.screen.receive(message, now);
        }
        if !connected && !self.closing.ended {
            // The engine died (P6).
            tracing::error!("the engine ended");
            self.client = None;
            self.screen.set_link(Link::Lost);
            self.connect(Missing::StartIfItDied, None);
        }
    }

    /// Without an engine it is lost, and never done later: an old GO must not
    /// sound.
    fn send(&self, message: ToEngine) {
        if let Some(client) = &self.client {
            client.send(message);
        }
    }

    /// Looks for another computer, away from here.
    fn reach(&self, place: Computer) {
        let waker = self.waker.clone();
        let port = u16::try_from(RemoteConfig::default().port).unwrap_or_default();
        self.away("fl-reach", move || {
            let wake = move || waker.wake();
            let name = device_name();
            let reached = RemoteClient::connect(&place.address, port, &place.code, &name, wake);
            Done::Reached(place, reached)
        });
    }

    /// Its screen, before anything arrives.
    fn screen_of(&self, name: &str) -> Screen {
        let mut screen = Screen::new();
        screen.touch = self.screen.touch;
        screen
            .library_notices
            .clone_from(&self.screen.library_notices);
        screen.view.controls = Some(name.to_owned());
        screen
    }

    fn reached(&mut self, place: Computer, reached: Result<RemoteClient, RemoteError>) {
        match reached {
            Ok(client) => {
                // The operator went back in the meantime.
                if self.other.is_none() && place.active {
                    return;
                }
                tracing::info!("another computer is controlled");
                let place = Computer {
                    active: true,
                    ..place
                };
                if let Err(error) = place.save(&self.paths.data) {
                    tracing::warn!(%error, "the other computer is not remembered");
                }
                self.screen.set_reached(None);
                let screen = match self.other.take() {
                    Some(other) => other.screen,
                    None => self.screen_of(&client.name),
                };
                let name = client.name.clone();
                let mut other = Other {
                    place,
                    screen,
                    client: Some(client),
                    reaching: false,
                    again: None,
                };
                other.screen.view.controls = Some(name);
                other.screen.set_link(Link::Ready);
                self.other = Some(other);
            }
            Err(error) => {
                if let Some(other) = &mut self.other
                    && !error.is_final()
                {
                    other.reaching = false;
                    other.again = Some(Instant::now() + AGAIN);
                    return;
                }
                // Only the operator can solve it.
                tracing::warn!(?error, "the other computer is not reached");
                self.play_here();
                self.screen.set_reached(Some(error));
            }
        }
    }

    /// Takes what the other computer says, and looks for it when it is lost.
    fn attend_other(&mut self, ctx: &egui::Context) {
        let Some(other) = &mut self.other else { return };
        let now = ctx.input(|i| i.time);
        if let Some(client) = &mut other.client {
            for message in client.poll() {
                other.screen.receive(message, now);
            }
            if !client.is_connected() {
                tracing::warn!("the other computer is lost");
                other.client = None;
                other.screen.set_link(Link::Lost);
            }
        }
        // The language and the keys are those of this device.
        let interface = &self.screen.view.config.interface;
        if other.screen.view.config.interface != *interface {
            let mut config = Box::new(other.screen.view.config.clone());
            config.interface = interface.clone();
            other.screen.receive(ToInterface::Config(config), now);
        }
        if other.client.is_some() || other.reaching {
            return;
        }
        let left = other
            .again
            .map(|at| at.saturating_duration_since(Instant::now()));
        if let Some(left) = left.filter(|left| !left.is_zero()) {
            // It may be drawn before for something else, so it is asked again.
            ctx.request_repaint_after(left);
        } else {
            other.reaching = true;
            let place = other.place.clone();
            self.reach(place);
        }
    }

    /// Back to the show of this device (R70).
    fn play_here(&mut self) {
        if let Some(mut other) = self.other.take() {
            other.place.active = false;
            if let Err(error) = other.place.save(&self.paths.data) {
                tracing::warn!(%error, "it is not remembered");
            }
        }
    }

    /// What is asked for on the screen of the other computer. Nothing of this
    /// device is touched.
    fn other_requests(&mut self, ctx: &egui::Context) {
        let Some(other) = &mut self.other else { return };
        let mut leaves = false;
        for request in other.screen.take_requests() {
            match request {
                Request::Engine(ToEngine::Command { command, age_us }) => {
                    // Without a connection it is lost, and never done later.
                    if let Some(client) = &other.client {
                        client.order(*command, asked(age_us));
                    }
                }
                Request::PlayHere => leaves = true,
                Request::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
                Request::OpenNotices(file) => {
                    self.screen.ask(Request::OpenNotices(file));
                }
                _ => {}
            }
        }
        if leaves {
            self.play_here();
        }
    }

    /// The one that is seen.
    fn seen(&mut self) -> &mut Screen {
        match &mut self.other {
            Some(other) => &mut other.screen,
            None => &mut self.screen,
        }
    }

    fn requests(&mut self, ctx: &egui::Context) {
        self.other_requests(ctx);
        for request in self.screen.take_requests() {
            match request {
                Request::Control(address, code) => match code.parse() {
                    Ok(code) => self.reach(Computer {
                        address,
                        code,
                        active: false,
                    }),
                    Err(_) => self.screen.set_reached(Some(RemoteError::Code)),
                },
                Request::PlayHere => self.play_here(),
                Request::Engine(message) => self.send(message),
                Request::Add(paths, place) => {
                    self.away("fl-files", move || Done::Add(media_files(&paths), place));
                }
                Request::Analyse(wanted) => {
                    if let Some(shapes) = &self.shapes {
                        shapes.want(wanted);
                    }
                }
                Request::ReadWhole(files) => {
                    let reading = self.readings.fetch_add(1, Ordering::Relaxed) + 1;
                    let readings = self.readings.clone();
                    let (done, waker) = (self.done.clone(), self.waker.clone());
                    self.away("fl-whole", move || {
                        set_current(Priority::Low, "whole files");
                        let goes_on = || readings.load(Ordering::Relaxed) == reading;
                        for file in files {
                            if !goes_on() {
                                break;
                            }
                            let whole = read_whole(&file, goes_on);
                            let _ = done.send(Done::Whole(file, whole));
                            waker.wake();
                        }
                        Done::AllWhole
                    });
                }
                Request::Measure(cues) => {
                    let turn = self.measures.fetch_add(1, Ordering::Relaxed) + 1;
                    let measures = self.measures.clone();
                    let (done, waker) = (self.done.clone(), self.waker.clone());
                    let folder = self.paths.analysis();
                    self.away("fl-measure", move || {
                        set_current(Priority::Low, "loudness");
                        let goes_on = || measures.load(Ordering::Relaxed) == turn;
                        for what in cues {
                            let loud = match measure(folder.clone(), &what, &goes_on) {
                                Ok(Some(loud)) => Ok(loud),
                                Ok(None) => return Done::Nothing,
                                Err(error) => Err(error),
                            };
                            let _ = done.send(Done::Measured(what, loud));
                            waker.wake();
                        }
                        Done::AllMeasured
                    });
                }
                Request::StopMeasuring => {
                    self.measures.fetch_add(1, Ordering::Relaxed);
                }
                Request::OpenReports => {
                    let (folder, system) = (self.paths.reports(), self.system.clone());
                    self.away("fl-reports", move || {
                        let made = std::fs::create_dir_all(&folder);
                        if let Err(error) = made.and_then(|()| system.open(&folder)) {
                            tracing::warn!(%error, "the reports cannot be shown");
                        }
                        Done::Shown
                    });
                }
                Request::OpenNotices(file) => {
                    let system = self.system.clone();
                    self.away("fl-notices", move || {
                        if let Err(error) = system.open(&file) {
                            tracing::warn!(%error, "the notices cannot be shown");
                        }
                        Done::Shown
                    });
                }
                Request::OpenShow if self.paths.has_shelf() => self.read_shows(None),
                Request::DeleteShow(show) => self.read_shows(Some(show)),
                Request::StopCopying => {
                    self.copies.fetch_add(1, Ordering::Relaxed);
                }
                Request::StopReading => {
                    self.readings.fetch_add(1, Ordering::Relaxed);
                }
                Request::Retry => {
                    self.screen.set_link(Link::Starting);
                    self.connect(Missing::Start, None);
                }
                Request::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
                Request::PickAudio(_)
                | Request::PickSeen(_)
                | Request::PickFileFor(_)
                | Request::OpenShow
                | Request::BringShow
                | Request::SaveShowAs
                | Request::SaveSheet { .. }
                | Request::SavePortable => self.dialog(request),
            }
        }
    }

    /// Saves the show with its media, away from the window and the sound.
    fn copy_to(&mut self, place: PathBuf) {
        let copy = self.copies.fetch_add(1, Ordering::Relaxed) + 1;
        let copies = self.copies.clone();
        let (done, waker) = (self.done.clone(), self.waker.clone());
        let doc = ShowDoc {
            id: self.screen.view.id.clone(),
            show: Show::clone(&self.screen.view.show),
        };
        self.screen.start_copying();
        let system = self.system.clone();
        self.away("fl-copy", move || {
            set_current(Priority::Low, "copy with media");
            let told = std::cell::Cell::new(None::<Instant>);
            let made = save_portable(&doc, &place, |bytes, total| {
                let is_time = told.get().is_none_or(|at| at.elapsed() > TOLD);
                if is_time {
                    told.set(Some(Instant::now()));
                    let _ = done.send(Done::Copying(bytes, total));
                    waker.wake();
                }
                copies.load(Ordering::Relaxed) == copy
            });
            Done::Copied(made.and_then(|made| {
                let folder = made.show.parent().unwrap_or(&made.show);
                let show = system
                    .deliver(folder)?
                    .join(made.show.file_name().unwrap_or_default());
                Ok(Portable { show, ..made })
            }))
        });
    }

    /// Asks the operator with what the system has, one thing at a time.
    fn dialog(&mut self, request: Request) {
        let view = &self.screen.view;
        let is_seen = |cue: &CueId| view.show.cue(*cue).is_some_and(|cue| cue.is_seen());
        let wanted = match &request {
            Request::PickSeen(_) => Wanted::Seen {
                many: true,
                kinds: [fl_video::PICTURES, fl_video::VIDEOS].concat(),
            },
            Request::PickFileFor(cue) if is_seen(cue) => Wanted::Seen {
                many: false,
                kinds: match view.show.cue(*cue).and_then(|cue| cue.file()) {
                    Some(_) => fl_video::VIDEOS.to_vec(),
                    None => fl_video::PICTURES.to_vec(),
                },
            },
            Request::PickAudio(_) | Request::PickFileFor(_) => Wanted::Audio {
                many: matches!(request, Request::PickAudio(_)),
                media: self.paths.media(&view.id, view.path.as_deref()),
            },
            Request::OpenShow | Request::BringShow => Wanted::Show,
            Request::SaveShowAs => {
                Wanted::ShowPlace(format!("{}.{SHOW}", file_name(&view.show.name, "show")))
            }
            Request::SaveSheet { extension, .. } => {
                let name = format!("{}.{extension}", file_name(&view.show.name, "show"));
                Wanted::SheetPlace(name, extension)
            }
            Request::SavePortable => Wanted::Folder,
            _ => return,
        };
        if std::mem::replace(&mut self.dialog, true) {
            return;
        }
        let folder = view.path.as_deref().and_then(|p| p.parent());
        let folder = folder.map(std::path::Path::to_path_buf);
        let (paths, system) = (self.paths.clone(), self.system.clone());
        self.away("fl-dialog", move || {
            // Media opens where it was chosen the last time.
            let is_audio = matches!(wanted, Wanted::Audio { .. } | Wanted::Seen { .. });
            let last = is_audio.then(|| load_audio_folder(&paths)).flatten();
            let files = match system.choose(&wanted, last.or(folder)) {
                Ok(files) => files,
                Err(why) => return Done::Refused(why),
            };
            let Some(first) = files.first().cloned() else {
                return Done::Nothing;
            };
            if is_audio
                && let Some(folder) = first.parent()
                && let Err(error) = save_audio_folder(&paths, folder)
            {
                tracing::warn!(%error, "the folder is not remembered");
            }
            match request {
                Request::PickAudio(place) | Request::PickSeen(place) => Done::Add(files, place),
                Request::PickFileFor(cue) => Done::File(cue, first),
                Request::OpenShow | Request::BringShow => Done::Open(first),
                Request::SaveShowAs => Done::SaveAs(with_extension(first)),
                Request::SaveSheet { text, extension } => {
                    let place = match write_sheet(first, extension, &text) {
                        Ok(place) => place,
                        Err(error) => return Done::Refused(error.to_string()),
                    };
                    if let Err(error) = system.open(&place) {
                        tracing::warn!(%error, "the cue list cannot be shown");
                    }
                    Done::Nothing
                }
                Request::SavePortable => Done::CopyTo(first),
                _ => Done::Nothing,
            }
        });
    }

    /// The shows that the application keeps, read away from here.
    fn read_shows(&self, delete: Option<PathBuf>) {
        let paths = self.paths.clone();
        let view = &self.screen.view;
        let open = view.path.clone().or_else(|| paths.draft_file(&view.id));
        self.away("fl-shows", move || {
            if let Some(show) = delete.filter(|show| Some(show) != open.as_ref())
                && let Err(error) = delete_show(&show, &paths)
            {
                tracing::error!(%error, "a show is not deleted");
            }
            Done::Shows(shelf(&paths), open)
        });
    }

    /// One step back; from the list, out of the application (N8).
    fn go_back(&mut self, ctx: &egui::Context) {
        if self.seen().back() {
        } else if self.seen().view.is_active() {
            self.system.hide();
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

/// Some systems give the name as it was typed.
fn with_extension(path: PathBuf) -> PathBuf {
    if path.extension().is_some() {
        return path;
    }
    path.with_extension(SHOW)
}

/// Writes the cue list where the operator said. A name that they typed
/// without its end is another file, and nobody asked them about that one: it
/// is not written over.
fn write_sheet(place: PathBuf, end: &str, text: &str) -> std::io::Result<PathBuf> {
    if place
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(end))
    {
        std::fs::write(&place, text)?;
        return Ok(place);
    }
    let mut name = place.into_os_string();
    name.push(".");
    name.push(end);
    let place = PathBuf::from(name);
    std::io::Write::write_all(&mut std::fs::File::create_new(&place)?, text.as_bytes())?;
    Ok(place)
}

impl eframe::App for Window {
    /// Also when the window is hidden: the engine must know that it lives.
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.attend(ctx);
        self.attend_other(ctx);
        if self.system.goes_back() {
            self.go_back(ctx);
        }
        let active = self.screen.view.is_active() || self.seen().view.is_active();
        self.system.keep_on(active);
        if ctx.input(|i| i.viewport().close_requested()) {
            self.screen.finish();
            self.requests(ctx);
            let connected = self.client.is_some();
            match self.closing.wanted(connected, Instant::now()) {
                Step::Close => self.system.leave(),
                Step::Ask => {
                    ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                    self.send(ToEngine::Close { stop: false });
                }
            }
        } else if self.closing.ended {
            self.system.leave();
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        #[cfg(not(target_os = "android"))]
        if let Some(window) = frame.winit_window() {
            self.screen.monitors = crate::projector::window::monitors(window);
        }
        #[cfg(target_os = "android")]
        let _ = frame;
        self.drawn = true;
        let screen = ui.max_rect();
        let room = self.system.room(screen, ui.ctx().pixels_per_point());
        if room == screen {
            self.seen().ui(ui);
        } else {
            ui.painter().rect_filled(screen, 0.0, theme::BG);
            let room = egui::UiBuilder::new().max_rect(room);
            ui.scope_builder(room, |ui| self.seen().ui(ui));
        }
        let ctx = ui.ctx().clone();
        self.requests(&ctx);
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.system.input(ctx, raw);
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        theme::BG.to_normalized_gamma_f32()
    }

    /// Only the place of the window is remembered.
    fn persist_egui_memory(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p5_the_window_waits_for_the_engine_but_not_for_ever() {
        let start = Instant::now();
        let mut closing = Closing::default();
        assert_eq!(closing.wanted(true, start), Step::Ask);
        assert_eq!(closing.wanted(true, start + CLOSE / 2), Step::Ask);
        // Something sounds: the operator is asked, and cancels.
        closing.answered();
        let later = start + CLOSE * 3;
        assert_eq!(closing.wanted(true, later), Step::Ask);
        assert_eq!(closing.wanted(true, later + CLOSE * 2), Step::Close);
        assert_eq!(Closing::default().wanted(false, start), Step::Close);
    }

    #[test]
    fn r137_a_sheet_never_takes_the_place_of_a_file_nobody_was_asked_about() {
        let dir = tempfile::tempdir().unwrap();
        let place = dir.path().join("Winter v1.2");
        let made = write_sheet(place.clone(), "html", "one").unwrap();
        assert_eq!(made, dir.path().join("Winter v1.2.html"));
        assert!(write_sheet(place, "html", "two").is_err());
        assert_eq!(std::fs::read_to_string(&made).unwrap(), "one");
        // The dialog asked about this one.
        assert!(write_sheet(made.clone(), "html", "two").is_ok());
        assert_eq!(std::fs::read_to_string(&made).unwrap(), "two");
    }

    #[test]
    fn a_show_has_a_name_that_every_system_takes() {
        assert_eq!(file_name(" Acto 1/2: ¿fin? ", "show"), "Acto 1-2- ¿fin-");
        assert_eq!(file_name("", "show"), "show");
        assert_eq!(with_extension("a/b".into()), PathBuf::from("a/b.fshow"));
        assert_eq!(with_extension("a/b.json".into()), PathBuf::from("a/b.json"));
    }
}

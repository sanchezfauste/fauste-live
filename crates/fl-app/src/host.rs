//! The engine process. The host joins the engine, the saver and the link. It
//! does no slow work itself: files and devices are looked at on threads of
//! their own.

use std::collections::VecDeque;
use std::fs::{File, TryLockError};
use std::path::PathBuf;
use std::process::Child;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, bounded, select, unbounded};
use fc_backends::AudioBackend;
use fl_control::{
    Control, Event as Heard, Order, Outlet, Status, SystemInputs, SystemOutputs, Told as Sent,
};
use fl_engine::director::{Director, EngineNotice, Setup, State};
use fl_engine::engine::{Engine, Message, View};
use fl_engine::reader::Readers;
use fl_link::remote::RemoteEvent;
use fl_link::{Kind, LinkNotice, Server, ServerEvent, ShowView, ToEngine, ToInterface, asked};
use fl_model::{
    Command, Config, ControlAction, DeviceRef, KeptTimes, Live, Mode, Notice, Outgoing, OutputId,
    Patch, Place, Show, Strip, Wall,
};
use fl_store::{
    OpenError, Opened, Paths, Reporter, SaveEvent, Saver, Session, ShowDoc, load_config,
    load_patch, load_session, load_show, save_config,
};

use crate::awake::Awake;
use crate::files::{Files, Found};
use crate::outside::Outside;
use crate::remotes::Remotes;
use crate::report::Report;
use crate::{audio, launch, logging};
#[cfg(not(target_os = "android"))]
use crate::{projector::Told, stage::Stage};

/// How often the interface gets the state while something moves.
const FRAME: Duration = Duration::from_millis(33);
const IDLE: Duration = Duration::from_millis(250);
/// How long the end waits for the sound to fade and for the interface.
const END: Duration = Duration::from_secs(1);
/// An order from outside that waited longer is of no use (R64).
const STALE: Duration = Duration::from_secs(1);
/// Notices kept for an interface that is not there.
const NOTICES: usize = 64;
/// Messages of the show that may wait to be sent.
const MESSAGES: usize = 256;

/// Runs the engine until it is told to close. It ends at once when another
/// one runs.
pub fn run(paths: &Paths) -> Result<(), String> {
    run_with(paths, audio::backends(), None)
}

/// `outside`: the service of the system where the engine lives, which has an
/// interface that nobody starts from here (spec §3.4).
pub fn run_with(
    paths: &Paths,
    backends: Vec<Arc<dyn AudioBackend>>,
    outside: Option<Arc<Outside>>,
) -> Result<(), String> {
    let backends = match &outside {
        Some(outside) => outside.around(backends),
        None => backends,
    };
    let text = |error: std::io::Error| error.to_string();
    std::fs::create_dir_all(&paths.data).map_err(text)?;
    // The system releases it however this process ends.
    let lock = File::create(paths.lock_file()).map_err(text)?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(()),
        Err(TryLockError::Error(error)) => return Err(text(error)),
    }
    // The service starts the engine again in the same process, so the log is
    // its own.
    let _log = match outside {
        Some(_) => None,
        None => logging::start(&paths.logs, "engine"),
    };
    tracing::info!(version = fl_link::VERSION, "the engine starts");
    let (config, warnings) = load_config(&paths.config_file());
    for warning in warnings {
        tracing::warn!(warning, "configuration");
    }
    let unresponsive = Duration::from_millis(config.interface.unresponsive_ms.into());
    let server = Server::start(&paths.data, unresponsive).map_err(text)?;
    let saver = Saver::spawn(paths.clone(), &config).map_err(text)?;
    let files = Files::spawn().map_err(text)?;
    let (configs, to_save) = unbounded::<Config>();
    let file = paths.config_file();
    let (config_kept, configs_kept) = bounded::<()>(0);
    away("fl-config", move || {
        let _kept = config_kept;
        for config in to_save {
            if let Err(error) = save_config(&file, &config) {
                tracing::error!(%error, "the configuration is not saved");
            }
        }
    });
    let awake = match outside {
        Some(_) => None,
        None => Some(Awake::spawn().map_err(text)?),
    };
    let control = Control::spawn(&config.control, Box::new(SystemInputs)).map_err(text)?;
    let messages = bounded(MESSAGES);
    let outputs = Arc::new(SystemOutputs);
    let outlet = Outlet::spawn(&config.control, outputs, messages.1.clone()).map_err(text)?;
    let remotes = Remotes::new(paths.data.clone(), &config.remote);
    let report = Report::new(Reporter::spawn(paths.reports()).map_err(text)?);
    let (done, results) = unbounded();
    let host = Host {
        loads: 0,
        paths: paths.clone(),
        config,
        backends,
        server,
        saver,
        files,
        configs,
        configs_kept,
        kind: Kind::default(),
        done,
        open: None,
        mode: Mode::default(),
        notices: VecDeque::new(),
        interface: Supervisor::default(),
        awake,
        outside: outside.clone(),
        control,
        heard: Status::default(),
        messages,
        outlet,
        midi_outputs: Vec::new(),
        remotes,
        report,
        #[cfg(not(target_os = "android"))]
        stage: outside.is_none().then(Stage::new),
    };
    let result = host.run(&results);
    if let Some(outside) = outside {
        outside.clear();
    }
    tracing::info!("the engine ends");
    result
}

/// What a thread did for the host.
enum Done {
    Loaded(Box<Loaded>),
    Devices(Vec<fl_link::Device>),
}

struct Loaded {
    /// Which one it was among those that were asked for.
    turn: u64,
    wanted: Wanted,
    result: Result<Opened, OpenError>,
    patch: Patch,
    default_device: Option<DeviceRef>,
}

#[derive(Clone)]
enum Wanted {
    New(String),
    File {
        path: PathBuf,
        /// The show of the last session: it goes on where it was.
        resume: Option<Session>,
    },
}

/// The show that is open.
struct Open {
    engine: Engine,
    id: String,
    /// Where it is saved.
    file: PathBuf,
    /// It has no place of its own yet.
    draft: bool,
    seen: View,
    /// What the interface was sent last.
    sent: Option<Arc<State>>,
}

impl Open {
    fn session(&self) -> Session {
        Session {
            show: Some(self.file.clone()),
            standby: self.seen.state.standby,
            mode: self.seen.state.mode,
            times: self.seen.times.clone(),
            still: self.seen.still,
        }
    }
}

struct Host {
    /// How many shows were going to be opened.
    loads: u64,
    paths: Paths,
    config: Config,
    backends: Vec<Arc<dyn AudioBackend>>,
    server: Server,
    saver: Saver,
    files: Files,
    /// Those to be saved, in order.
    configs: Sender<Config>,
    /// Closes when they are all saved.
    configs_kept: Receiver<()>,
    /// That of the last interface.
    kind: Kind,
    done: Sender<Done>,
    open: Option<Open>,
    /// It stays when another show is opened (R32).
    mode: Mode,
    notices: VecDeque<LinkNotice>,
    interface: Supervisor,
    /// `None`: the service does it.
    awake: Option<Awake>,
    outside: Option<Arc<Outside>>,
    control: Control,
    /// What is heard from outside.
    heard: Status,
    /// The messages of the show on their way to `outlet`, and what stays if
    /// it falls.
    messages: (Sender<Outgoing>, Receiver<Outgoing>),
    outlet: Outlet,
    midi_outputs: Vec<String>,
    /// The devices that control this one.
    remotes: Remotes,
    report: Report,
    /// What is projected. `None`: this device does not.
    #[cfg(not(target_os = "android"))]
    stage: Option<Stage>,
}

pub(crate) fn is_active(state: &State) -> bool {
    !state.voices.is_empty() || !state.timers.is_empty()
}

/// The output that an order of the mixer is for, and what changes in it.
fn strip_of(order: &Order, show: &Show) -> Option<(OutputId, Strip)> {
    let (place, change) = match order {
        Order::Output { place, change } => (*place, *change),
        Order::Do(ControlAction::Mute(place)) => (*place, Strip::TurnMute),
        _ => return None,
    };
    let index = usize::try_from(place).ok()?.checked_sub(1)?;
    Some((show.outputs.get(index)?.id, change))
}

/// What an order means in this show.
fn command_of(order: &Order, show: &Show) -> Option<Command> {
    Some(match order {
        // Of the mixer: `strip_of`.
        Order::Output { .. } | Order::Do(ControlAction::Level(_) | ControlAction::Mute(_)) => {
            return None;
        }
        Order::Standby(number) => {
            let mut cues = show.cues.iter();
            Command::Standby(cues.find(|cue| cue.number == *number)?.id)
        }
        Order::Do(ControlAction::Go) => Command::Go { repeat: false },
        Order::Do(ControlAction::FadeStopAll) => Command::FadeStopAll,
        Order::Do(ControlAction::Panic) => Command::Panic,
        Order::Do(ControlAction::Pause) => Command::PauseAll,
        Order::Do(ControlAction::Resume) => Command::ResumeAll,
        Order::Do(ControlAction::Black) => Command::Black,
        Order::Do(ControlAction::Next) => Command::StandbyNext,
        Order::Do(ControlAction::Previous) => Command::StandbyPrevious,
        Order::Do(ControlAction::Panel(place)) => {
            let index = usize::try_from(*place).ok()?.checked_sub(1)?;
            Command::Press(show.panel.get(index)?.cue.id)
        }
    })
}

fn show_view(open: &Open) -> ShowView {
    ShowView {
        id: open.id.clone(),
        show: open.seen.show.clone(),
        patch: open.seen.patch.clone(),
        path: (!open.draft).then(|| open.file.clone()),
    }
}

/// Whether an order is of no use any more (R64). Those that stop always are.
fn is_late(command: &Command, waited: Duration) -> bool {
    let stops = matches!(
        command,
        Command::FadeStopAll | Command::Panic | Command::StopCue(_)
    );
    waited > STALE && !stops
}

impl Host {
    fn run(mut self, results: &Receiver<Done>) -> Result<(), String> {
        let session = load_session(&self.paths);
        self.mode = session.mode;
        self.load(match session.show.clone() {
            Some(path) => Wanted::File {
                path,
                resume: Some(session),
            },
            None => Wanted::New(String::new()),
        });
        loop {
            let wait = if self.is_busy() { FRAME } else { IDLE };
            let saved = self.saver.events().clone();
            let orders = self.control.events().clone();
            let told = self.outlet.told().clone();
            let devices = self.remotes.events();
            let projected = self.projections();
            select! {
                recv(self.server.events()) -> event => match event {
                    Ok(event) => {
                        if self.link(event) {
                            self.close();
                            return Ok(());
                        }
                    }
                    Err(_) => {
                        self.close();
                        return Err("the link ended".to_owned());
                    }
                },
                recv(results) -> done => match done {
                    Ok(Done::Loaded(loaded)) => self.loaded(*loaded),
                    Ok(Done::Devices(devices)) => {
                        self.tell(ToInterface::Devices(devices));
                    }
                    Err(_) => {}
                },
                recv(self.files.found) -> found => match found {
                    Ok((file, what)) => {
                        self.learn(file, what);
                        // Those of a whole show come one after another.
                        while let Ok((file, what)) = self.files.found.try_recv() {
                            self.learn(file, what);
                        }
                        self.send_files();
                    }
                    Err(_) => self.restart_files(),
                },
                recv(orders) -> event => match event {
                    Ok(event) => self.controlled(event),
                    Err(_) => self.restart_control(),
                },
                recv(told) -> event => match event {
                    Ok(event) => self.told(event),
                    Err(_) => self.restart_outlet(),
                },
                recv(devices) -> event => {
                    if let Ok(event) = event {
                        self.device(event);
                    }
                }
                recv(projected) -> answer => {
                    if let Ok(answer) = answer {
                        self.projected(answer);
                    }
                }
                recv(saved) -> event => match event {
                    Ok(event) => self.saved(event),
                    Err(_) => self.restart_saver(),
                },
                default(wait) => {}
            }
            self.follow();
            self.project();
            if let Some(status) = self.remotes.look() {
                self.tell(ToInterface::Remote(status));
            }
            if self
                .open
                .as_ref()
                .is_some_and(|open| !open.engine.is_running())
            {
                // Without the director there is no show. The interface starts
                // another engine, which opens it again (P6).
                self.saver.finish();
                return Err("the director fell".to_owned());
            }
            let connected = self.server.is_connected();
            let starts = self.outside.is_none();
            if starts && self.interface.look(connected, &self.config, Instant::now()) {
                self.start_interface();
            }
        }
    }

    #[cfg(target_os = "android")]
    fn projections(&self) -> Receiver<()> {
        crossbeam_channel::never()
    }

    #[cfg(target_os = "android")]
    fn projected(&mut self, (): ()) {}

    #[cfg(target_os = "android")]
    fn project(&mut self) {}

    #[cfg(not(target_os = "android"))]
    fn projections(&self) -> Receiver<(u64, Told)> {
        let told = self.stage.as_ref().map(|stage| stage.told.clone());
        told.unwrap_or_else(crossbeam_channel::never)
    }

    /// Something that the projection says.
    #[cfg(not(target_os = "android"))]
    fn projected(&mut self, answer: (u64, Told)) {
        let told = self.stage.as_mut().and_then(|stage| stage.hear(answer));
        match told {
            Some(Told::Failed { file, why }) => {
                tracing::warn!(file = %file.display(), why, "it is not seen");
                if let Some(open) = &self.open {
                    self.report.not_seen(&file, &why, &open.seen.show);
                }
                self.notice(LinkNotice::NotSeen { file, why });
            }
            Some(Told::Key(action)) => {
                // The same key pauses and goes on (U27).
                let waits = |open: &Open| {
                    let voices = &open.seen.state.voices;
                    voices.iter().any(|v| v.paused) && voices.iter().all(|v| v.paused)
                };
                let action = match action {
                    ControlAction::Pause if self.open.as_ref().is_some_and(waits) => {
                        ControlAction::Resume
                    }
                    action => action,
                };
                let order = Order::Do(action);
                let at = Instant::now();
                self.controlled(Heard::Order { order, at });
            }
            Some(Told::Closed) => {
                let mut config = self.config.clone();
                config.projection.place = Place::None;
                self.set_config(config);
            }
            Some(Told::Alive(_)) | None => {}
        }
    }

    /// Tells the projection what must be seen.
    #[cfg(not(target_os = "android"))]
    fn project(&mut self) {
        let (Some(stage), Some(open)) = (&mut self.stage, &self.open) else {
            return;
        };
        let files = self.files.of(&open.seen.show);
        stage.follow(&open.seen.state, &open.seen.show, &files, &self.config);
        let before = stage.said().clone();
        if let Some(status) = stage.news() {
            if status.lost != before.lost || status.fallen != before.fallen {
                self.report.projection(&status, &open.seen.show);
            }
            self.tell(ToInterface::Projection(status));
        }
    }

    /// The saver fell. The show that is open is written again, whole.
    fn restart_saver(&mut self) {
        tracing::error!("the saver fell and is started again");
        match Saver::spawn(self.paths.clone(), &self.config) {
            Ok(saver) => {
                self.saver = saver;
                self.save();
            }
            Err(error) => {
                tracing::error!(%error, "nothing is saved");
                std::thread::sleep(FRAME);
            }
        }
    }

    fn restart_control(&mut self) {
        tracing::error!("the control from outside fell and is started again");
        match Control::spawn(&self.config.control, Box::new(SystemInputs)) {
            Ok(control) => self.control = control,
            Err(_) => std::thread::sleep(FRAME),
        }
    }

    fn restart_outlet(&mut self) {
        tracing::error!("the messages fell and are started again");
        let (outputs, queue) = (Arc::new(SystemOutputs), self.messages.1.clone());
        match Outlet::spawn(&self.config.control, outputs, queue) {
            Ok(outlet) => self.outlet = outlet,
            Err(_) => std::thread::sleep(FRAME),
        }
    }

    /// Something about the messages to other devices (R131, R135).
    fn told(&mut self, told: Sent) {
        match told {
            Sent::NotSent { cue, to, why } => {
                let notice = EngineNotice::NotSent { cue, to, why };
                if let Some(open) = &self.open {
                    self.report.notice(&notice, &open.seen.show);
                }
                self.notice(LinkNotice::Engine(notice));
            }
            Sent::Destination { name, lost } => {
                if let Some(open) = &self.open {
                    self.report.destination(&name, lost, &open.seen.show);
                }
                self.notice(LinkNotice::Destination { name, lost });
            }
            Sent::Outputs(names) => {
                self.midi_outputs.clone_from(&names);
                self.tell(ToInterface::MidiOutputs(names));
            }
        }
    }

    /// Something from a controller or from another program (R61).
    fn controlled(&mut self, event: Heard) {
        match event {
            Heard::Order { order, at } => {
                let waited = at.elapsed();
                let show = self.open.as_ref().map(|open| &open.seen.show);
                if let Some((output, change)) = show.and_then(|show| strip_of(&order, show)) {
                    // A level says how it must be. A turn that comes late would
                    // leave it as nobody expects.
                    if change != Strip::TurnMute || waited <= STALE {
                        self.engine(Message::Strip(output, change));
                    }
                    return;
                }
                match show.and_then(|show| command_of(&order, show)) {
                    Some(command) if is_late(&command, waited) => {
                        tracing::warn!(?order, ?waited, "an order came too late");
                    }
                    Some(command) => {
                        tracing::info!(?order, "from outside");
                        self.engine(Message::Command {
                            command: Box::new(command),
                            asked: at,
                        });
                    }
                    None => tracing::info!(?order, "nothing in the show answers to it"),
                }
            }
            Heard::Learnt(trigger) => self.tell(ToInterface::Learnt(trigger)),
            Heard::Status(status) => {
                if let Some(error) = &status.osc_error
                    && self.heard.osc_error.is_none()
                {
                    self.notice(LinkNotice::OscRefused(error.clone()));
                }
                self.heard = status.clone();
                self.tell(ToInterface::Control(status));
            }
            Heard::Input { name, lost } => self.notice(LinkNotice::Input { name, lost }),
        }
    }

    /// Something from another device (R66 to R69).
    fn device(&mut self, event: RemoteEvent) {
        match event {
            RemoteEvent::Connected { id, name } => {
                tracing::info!(name, "a device controls this one");
                for message in self.whole() {
                    self.remotes.send_to(id, message);
                }
                self.notice(LinkNotice::Device { name, lost: false });
            }
            RemoteEvent::Gone { name, .. } => {
                tracing::info!(name, "a device is gone");
                self.notice(LinkNotice::Device { name, lost: true });
            }
            RemoteEvent::Order { id, command, asked } => {
                let waited = asked.elapsed();
                if is_late(&command, waited) {
                    tracing::warn!(?command, ?waited, "an order came too late");
                    let late = ToInterface::Notice(LinkNotice::TooLate);
                    self.remotes.send_to(id, late);
                    return;
                }
                tracing::info!(?command, id, "from a device");
                let command = *command;
                self.engine(Message::Command {
                    command: Box::new(command),
                    asked,
                });
            }
        }
    }

    /// All that a device needs to know when it enters.
    fn whole(&self) -> Vec<ToInterface> {
        let config = Box::new(self.config.clone());
        let outputs = ToInterface::MidiOutputs(self.midi_outputs.clone());
        let mut all = vec![ToInterface::Config(config), outputs];
        #[cfg(not(target_os = "android"))]
        if let Some(stage) = &self.stage {
            all.push(ToInterface::Projection(stage.said().clone()));
        }
        if let Some(open) = &self.open {
            all.push(ToInterface::Show(show_view(open)));
            all.push(ToInterface::State(open.seen.state.clone()));
            all.push(ToInterface::Files(self.files.of(&open.seen.show)));
        }
        all
    }

    fn restart_files(&mut self) {
        tracing::error!("the thread of the files fell and is started again");
        match Files::spawn() {
            Ok(files) => {
                self.files = files;
                self.follow_files();
            }
            Err(_) => std::thread::sleep(FRAME),
        }
    }

    fn learn(&mut self, file: PathBuf, what: Found) {
        if self.files.learn(file.clone(), what) {
            self.engine(Message::FileChanged(file));
        }
    }

    fn follow_files(&mut self) {
        if let Some(open) = &self.open {
            self.files.follow(&open.seen.show);
        }
    }

    fn send_files(&self) {
        if let Some(open) = &self.open {
            let files = self.files.of(&open.seen.show);
            self.tell(ToInterface::Files(files));
        }
    }

    /// It takes effect even if it cannot be saved.
    fn set_config(&mut self, mut config: Config) {
        config.clamp();
        self.engine(Message::SetConfig(Box::new(config.clone())));
        if config != self.config {
            tracing::info!(?config, "the configuration changes");
            self.control.set_config(&config.control);
            self.outlet.set_config(&config.control);
            self.remotes.set_config(&config.remote);
            #[cfg(not(target_os = "android"))]
            if let Some(stage) = self
                .stage
                .as_mut()
                .filter(|_| config.projection != self.config.projection)
            {
                stage.forgive();
            }
            self.config = config;
            let _ = self.configs.send(self.config.clone());
        }
        self.tell(ToInterface::Config(Box::new(self.config.clone())));
    }

    fn is_busy(&self) -> bool {
        self.server.is_connected()
            || self.config.projection.place != Place::None
            || !self.remotes.status().devices.is_empty()
            || self
                .open
                .as_ref()
                .is_some_and(|open| is_active(&open.seen.state))
    }

    /// Whether something sounds or will by itself, asking the engine.
    fn sounds(&self) -> bool {
        let sounding = |open: &Open| is_active(&open.engine.view().state);
        self.open.as_ref().is_some_and(sounding)
    }

    /// Returns whether the application must close.
    fn link(&mut self, event: ServerEvent) -> bool {
        match event {
            ServerEvent::Connected(kind) => {
                tracing::info!("an interface is connected");
                self.kind = kind;
                self.tell(ToInterface::Config(Box::new(self.config.clone())));
                self.interface.connected();
                self.tell(ToInterface::Control(self.heard.clone()));
                self.tell(ToInterface::MidiOutputs(self.midi_outputs.clone()));
                self.tell(ToInterface::Remote(self.remotes.status().clone()));
                #[cfg(not(target_os = "android"))]
                if let Some(stage) = &self.stage {
                    self.tell(ToInterface::Projection(stage.said().clone()));
                }
                if let Some(open) = &mut self.open {
                    open.sent = None;
                }
                self.send_show();
                for notice in self.notices.drain(..) {
                    self.server.send(ToInterface::Notice(notice));
                }
            }
            ServerEvent::Gone { goodbye } => {
                tracing::info!(goodbye, "the interface is gone");
                self.control.learn(false);
                if !goodbye {
                    self.interface.fell();
                }
            }
            ServerEvent::Message(message) => return self.message(*message),
        }
        false
    }

    fn message(&mut self, message: ToEngine) -> bool {
        match message {
            ToEngine::Command { command, age_us } => self.engine(Message::Command {
                command,
                asked: asked(age_us),
            }),
            ToEngine::Listen { cue, from_secs } => {
                self.engine(Message::Listen { cue, from_secs });
            }
            ToEngine::Learn(on) => self.control.learn(on),
            // In Show only the list sends (U34).
            ToEngine::SendNow { cue, message } => {
                if self.mode == Mode::Rehearsal {
                    let at = Instant::now();
                    let _ = self.messages.0.try_send(Outgoing { cue, message, at });
                }
            }
            ToEngine::RenewCode => self.remotes.renew(),
            ToEngine::Select(cue) => self.engine(Message::Select(cue)),
            ToEngine::Tone(output) => self.engine(Message::Tone(output)),
            ToEngine::Strip(output, change) => self.engine(Message::Strip(output, change)),
            ToEngine::SetPatch(patch) => self.engine(Message::SetPatch(patch)),
            // The default device goes on through what the system chose now.
            ToEngine::SendElsewhere { lost, to, .. } if lost == to => {
                if let Some(outside) = &self.outside {
                    outside.set_gone(false);
                }
            }
            ToEngine::SendElsewhere { lost, to, channels } => {
                self.engine(Message::SendElsewhere { lost, to, channels });
            }
            ToEngine::SetConfig(config) => self.set_config(*config),
            ToEngine::NewShow { .. } | ToEngine::Open(_) if self.mode == Mode::Show => {
                let locked = EngineNotice::Show(Notice::Locked);
                self.notice(LinkNotice::Engine(locked));
            }
            ToEngine::NewShow { name } => self.load(Wanted::New(name)),
            ToEngine::Open(path) => self.load(Wanted::File { path, resume: None }),
            ToEngine::SaveAs(path) => self.save_as(path),
            ToEngine::Devices => {
                let (backends, done) = (self.backends.clone(), self.done.clone());
                away("fl-devices", move || {
                    let _ = done.send(Done::Devices(audio::devices(&backends)));
                });
            }
            ToEngine::Close { stop } => {
                if stop || !self.sounds() {
                    return true;
                }
                self.tell(ToInterface::ConfirmClose);
            }
            // The link attends to these.
            ToEngine::Hello { .. } | ToEngine::Pong(_) | ToEngine::Leave => {}
        }
        false
    }

    fn engine(&self, message: Message) {
        if let Some(open) = &self.open {
            open.engine.send(message);
        }
    }

    /// To the interface, and to the devices what is for them.
    fn tell(&self, message: ToInterface) {
        self.remotes.send(&message);
        self.server.send(message);
    }

    fn notice(&mut self, notice: LinkNotice) {
        self.tell(ToInterface::Notice(notice.clone()));
        if self.server.is_connected() {
            return;
        }
        if self.notices.len() == NOTICES {
            self.notices.pop_front();
        }
        self.notices.push_back(notice);
    }

    /// Reads a show away from here.
    fn load(&mut self, wanted: Wanted) {
        if self.sounds() {
            self.notice(LinkNotice::StillSounding);
            return;
        }
        self.loads += 1;
        let turn = self.loads;
        let (paths, backups) = (self.paths.clone(), self.config.store.backups);
        let (backends, done) = (self.backends.clone(), self.done.clone());
        // It may be the show that is open, with edits to be written.
        let flusher = self.saver.flusher();
        away("fl-loader", move || {
            if let Some(flusher) = flusher {
                flusher.flush();
            }
            let result = match &wanted {
                Wanted::New(name) => Ok(Opened {
                    doc: ShowDoc::new(Show::new(name)),
                    warnings: Vec::new(),
                    backup: None,
                }),
                Wanted::File { path, .. } => load_show(path, backups),
            };
            let patch = match &result {
                Ok(opened) => load_patch(&paths, &opened.doc.id),
                Err(_) => Patch::default(),
            };
            let loaded = Loaded {
                turn,
                wanted,
                result,
                patch,
                default_device: audio::default_device(&backends),
            };
            let _ = done.send(Done::Loaded(Box::new(loaded)));
        });
    }

    fn loaded(&mut self, loaded: Loaded) {
        let Loaded {
            turn,
            wanted,
            result,
            patch,
            default_device,
        } = loaded;
        // Another one was asked for after it, and may have come before.
        if turn != self.loads {
            return;
        }
        // A GO may have come meanwhile.
        if self.sounds() {
            self.notice(LinkNotice::StillSounding);
            return;
        }
        let opened = match (result, &wanted) {
            (Ok(opened), _) => opened,
            (Err(error), Wanted::File { path, .. }) => {
                tracing::error!(path = %path.display(), %error, "a show was not opened");
                self.notice(LinkNotice::NotOpened {
                    path: path.clone(),
                    error,
                });
                if self.open.is_none() {
                    self.load(Wanted::New(String::new()));
                }
                return;
            }
            (Err(_), Wanted::New(_)) => return,
        };
        let id = opened.doc.id.clone();
        let draft = self.paths.draft_file(&id).unwrap_or_default();
        let (file, resume) = match wanted {
            Wanted::New(_) => (draft.clone(), None),
            Wanted::File { path, resume } => (path, resume),
        };
        let show = opened.doc.show.clone();
        let live = match resume {
            Some(session) => Live::resume(show, session.standby)
                .in_mode(self.mode)
                .with_times(session.times)
                .with_still(session.still),
            None => Live::new(show, None).in_mode(self.mode),
        };
        let engine = self.start_engine(live, patch, default_device);
        let Some(engine) = engine else { return };
        tracing::info!(file = %file.display(), "a show is open");
        if let Some(n) = opened.backup {
            self.notice(LinkNotice::FromBackup(n));
        }
        if !opened.warnings.is_empty() {
            self.notice(LinkNotice::Repaired(opened.warnings));
        }
        let seen = engine.view();
        self.report.open(seen.state.mode, &seen.show, &self.config);
        let is_draft = file == draft;
        self.open = Some(Open {
            engine,
            id,
            draft: is_draft,
            file,
            seen,
            sent: None,
        });
        self.keep_session();
        if is_draft || opened.backup.is_some() {
            self.save();
        }
        self.follow_files();
        self.send_show();
    }

    fn start_engine(
        &mut self,
        live: Live,
        patch: Patch,
        default_device: Option<DeviceRef>,
    ) -> Option<Engine> {
        let readers = Readers::spawn();
        let engine = readers.and_then(|readers| {
            // The show before leaves the devices free.
            self.open = None;
            let setup = Setup {
                live,
                patch,
                config: self.config.clone(),
                backends: self.backends.clone(),
                default_device,
                readers,
                clock: Box::new(wall),
                messages: Some(self.messages.0.clone()),
                threads: true,
            };
            Engine::spawn(Director::new(setup, Instant::now()))
        });
        engine
            .inspect_err(|error| tracing::error!(%error, "the show does not start"))
            .ok()
    }

    fn keep_session(&self) {
        if let Some(open) = &self.open {
            self.saver.session(open.session());
        }
    }

    /// Saves the show as it was last seen.
    fn save(&self) {
        if let Some(open) = &self.open {
            let doc = ShowDoc {
                id: open.id.clone(),
                show: Show::clone(&open.seen.show),
            };
            self.saver.show(open.file.clone(), doc);
        }
    }

    fn save_as(&mut self, path: PathBuf) {
        self.follow();
        let Some(open) = &mut self.open else { return };
        open.file = path;
        open.draft = false;
        self.save();
        self.keep_session();
        self.send_show();
    }

    fn saved(&mut self, event: SaveEvent) {
        if let Some(open) = &self.open {
            self.report.save(&event, &open.seen.show);
        }
        self.notice(LinkNotice::Save(event));
    }

    /// While there is a show, the computer does not sleep (A1).
    fn keep_awake(&mut self) {
        let mode = self.mode;
        let active = self.open.as_ref().is_some_and(|open| {
            is_active(&open.seen.state) || open.seen.state.screen.shown.is_some()
        });
        let Some(awake) = &mut self.awake else {
            self.tell_outside();
            return;
        };
        awake.want(mode == Mode::Show || active);
        // The log has why. Out of the show it is no trouble.
        let refused = awake.refused.try_iter().count();
        for _ in (0..refused).filter(|_| mode == Mode::Show) {
            self.notice(LinkNotice::MaySleep);
        }
    }

    fn tell_outside(&mut self) {
        let Some(outside) = self.outside.clone() else {
            return;
        };
        if let Some(open) = &self.open {
            outside.tell(&open.seen.show, &open.seen.state);
        }
        if outside.was_taken() {
            tracing::warn!("another application took the sound");
            self.notice(LinkNotice::SoundTaken);
        }
    }

    /// Takes what is new in the engine to the disk and to the interface.
    fn follow(&mut self) {
        self.keep_awake();
        let Some(open) = &mut self.open else { return };
        // The engine says what happened before what it has to warn of, so what
        // a notice is about is always there.
        let notices = open.engine.notices();
        let records = open.engine.records();
        let new = open.engine.view();
        let before = std::mem::replace(&mut open.seen, new);
        let new = &open.seen;
        self.report.records(records, &new.show, &self.config);
        for notice in &notices {
            self.report.notice(notice, &new.show);
        }
        let show = !Arc::ptr_eq(&before.show, &new.show);
        let patch = !Arc::ptr_eq(&before.patch, &new.patch);
        if patch {
            self.saver.patch(open.id.clone(), Patch::clone(&new.patch));
        }
        self.mode = new.state.mode;
        let kept = |view: &View| {
            let state = &view.state;
            (state.standby, state.mode, view.times.clone(), view.still)
        };
        let is_other = kept(&before) != kept(new);
        if is_other {
            self.saver.session(open.session());
        }
        if show {
            self.save();
            self.follow_files();
        }
        // The show goes first: the state may name a new cue.
        if show || patch {
            self.send_show();
        } else {
            self.send_state();
        }
        for notice in notices {
            self.notice(LinkNotice::Engine(notice));
        }
    }

    fn send_show(&mut self) {
        if let Some(open) = &self.open {
            self.tell(ToInterface::Show(show_view(open)));
        }
        self.send_state();
        self.send_files();
    }

    fn send_state(&mut self) {
        if let Some(open) = &mut self.open
            && open.sent.as_ref() != Some(&open.seen.state)
        {
            let state = open.seen.state.clone();
            open.sent = Some(state.clone());
            self.tell(ToInterface::State(state));
        }
    }

    fn start_interface(&mut self) {
        let started = launch::process(match self.kind {
            Kind::Window => &["--restarted"],
            Kind::Text => &["console", "--restarted"],
        })
        .and_then(|mut c| c.spawn());
        match started {
            Ok(child) => {
                tracing::warn!(pid = child.id(), "the interface is started again");
                self.interface.started(child);
            }
            Err(error) => tracing::error!(%error, "the interface does not start"),
        }
    }

    /// Ends in order: silence, everything saved, and goodbye (P5).
    fn close(mut self) {
        self.follow();
        #[cfg(not(target_os = "android"))]
        if let Some(stage) = &mut self.stage {
            stage.close();
        }
        self.report.end();
        self.engine(Message::Command {
            command: Box::new(Command::Panic),
            asked: Instant::now(),
        });
        let until = Instant::now() + END;
        // The director first takes the order, and then the sound goes down.
        std::thread::sleep(Duration::from_millis(20));
        while self.sounds() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        self.follow();
        // It was no failure: the times are accepted again (R103).
        if let Some(open) = &self.open {
            self.saver.session(Session {
                times: KeptTimes::default(),
                still: None,
                ..open.session()
            });
        }
        self.open = None;
        // From now on nobody finds this engine.
        let _ = std::fs::remove_file(fl_link::endpoint_file(&self.paths.data));
        for event in self.saver.finish() {
            self.server
                .send(ToInterface::Notice(LinkNotice::Save(event)));
        }
        drop(self.configs);
        let _ = self.configs_kept.recv_timeout(END);
        self.server.close(END);
    }
}

/// What the clock of the computer says, in the place where it is.
fn wall() -> Wall {
    let now = jiff::ZonedDateTime::now();
    let offset = i64::from(now.offset().seconds()) * 1000;
    let ms = now.timestamp().as_millisecond().saturating_add(offset);
    Wall {
        day: ms.div_euclid(86_400_000),
        ms: u32::try_from(ms.rem_euclid(86_400_000)).unwrap_or(0),
    }
}

fn away(name: &str, work: impl FnOnce() + Send + 'static) {
    let spawned = std::thread::Builder::new()
        .name(name.to_owned())
        .spawn(work);
    if let Err(error) = spawned {
        tracing::error!(%error, name, "no thread");
    }
}

/// Decides when the interface is started again (P3).
#[derive(Default)]
struct Supervisor {
    /// The one this process started, until it connects.
    coming: Option<Child>,
    /// Those that connected, to know when they end.
    others: Vec<Child>,
    falls: VecDeque<Instant>,
    needed: bool,
    gave_up: bool,
}

impl Supervisor {
    fn connected(&mut self) {
        self.needed = false;
        self.gave_up = false;
        self.others.extend(self.coming.take());
    }

    fn fell(&mut self) {
        self.needed = true;
    }

    fn started(&mut self, child: Child) {
        self.coming = Some(child);
    }

    /// Whether to start an interface now.
    fn look(&mut self, connected: bool, config: &Config, now: Instant) -> bool {
        self.others
            .retain_mut(|child| matches!(child.try_wait(), Ok(None)));
        if let Some(child) = &mut self.coming
            && !matches!(child.try_wait(), Ok(None))
        {
            // It ended before it connected.
            self.coming = None;
            self.needed = true;
        }
        if !self.needed || connected {
            self.needed = false;
            return false;
        }
        self.needed = false;
        let window = Duration::from_secs(config.interface.restart_window_secs.into());
        self.falls
            .retain(|at| now.saturating_duration_since(*at) < window);
        if self.falls.len() >= config.interface.max_restarts as usize {
            if !self.gave_up {
                self.gave_up = true;
                tracing::error!("the interface keeps falling and is not started again");
            }
            return false;
        }
        self.falls.push_back(now);
        true
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::indexing_slicing)]

    use super::*;

    /// A process that ends at once.
    fn falls(supervisor: &mut Supervisor) {
        let program = std::env::current_exe().unwrap();
        let mut command = std::process::Command::new(program);
        command.arg("--list").stdout(std::process::Stdio::null());
        supervisor.started(command.spawn().unwrap());
        while matches!(supervisor.coming.as_mut().unwrap().try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Two cues with the numbers 1 and 2, and a button in the panel.
    fn show() -> Show {
        let mut show = Show::new("Winter");
        let cue = |show: &Show, number: &str| {
            let audio = fl_model::AudioCue::new("/a.wav".into(), show);
            let mut cue = fl_model::NewCue::new("A", fl_model::CueKind::Audio(audio));
            cue.number = number.into();
            cue
        };
        for number in ["1", "2"] {
            show.push(cue(&show, number));
        }
        show.insert_button(0, cue(&show, ""), String::new());
        show
    }

    #[test]
    fn r61_an_order_is_a_command_of_the_operator() {
        let show = show();
        let of = |order| command_of(&order, &show);
        let act = |action| of(Order::Do(action));
        let go = Command::Go { repeat: false };
        assert_eq!(act(ControlAction::Go), Some(go));
        assert_eq!(act(ControlAction::FadeStopAll), Some(Command::FadeStopAll));
        assert_eq!(act(ControlAction::Panic), Some(Command::Panic));
        assert_eq!(act(ControlAction::Pause), Some(Command::PauseAll));
        assert_eq!(act(ControlAction::Resume), Some(Command::ResumeAll));
        assert_eq!(act(ControlAction::Black), Some(Command::Black));
        assert_eq!(act(ControlAction::Next), Some(Command::StandbyNext));
        assert_eq!(act(ControlAction::Previous), Some(Command::StandbyPrevious));
        let button = show.panel[0].cue.id;
        assert_eq!(act(ControlAction::Panel(1)), Some(Command::Press(button)));
        for place in [0, 2, u32::MAX] {
            assert_eq!(act(ControlAction::Panel(place)), None);
        }
        let standby = Command::Standby(show.cues[1].id);
        assert_eq!(of(Order::Standby("2".into())), Some(standby));
        assert_eq!(of(Order::Standby("3".into())), None);
    }

    #[test]
    fn r163_an_order_finds_the_output_in_its_place() {
        let show = show();
        let main = show.outputs[0].id;
        let of = |place| strip_of(&Order::Do(ControlAction::Mute(place)), &show);
        assert_eq!(of(1), Some((main, Strip::TurnMute)));
        for place in [0, 2, u32::MAX] {
            assert_eq!(of(place), None);
        }
        let change = Strip::Level(fl_model::Level::OFF);
        let order = Order::Output { place: 1, change };
        assert_eq!(strip_of(&order, &show), Some((main, change)));
        assert_eq!(command_of(&order, &show), None);
    }

    #[test]
    fn r64_a_late_order_does_nothing_unless_it_stops() {
        let show = show();
        let after = |action, waited| {
            let command = command_of(&Order::Do(action), &show).unwrap();
            Some(command).filter(|command| !is_late(command, waited))
        };
        let late = STALE + Duration::from_millis(1);
        for action in [
            ControlAction::Go,
            ControlAction::Next,
            ControlAction::Previous,
            ControlAction::Pause,
            ControlAction::Resume,
            ControlAction::Panel(1),
        ] {
            assert!(after(action, STALE).is_some());
            assert_eq!(after(action, late), None);
        }
        assert!(is_late(&Command::Standby(show.cues[1].id), late));
        assert!(!is_late(&Command::StopCue(show.cues[1].id), late));
        for action in [ControlAction::FadeStopAll, ControlAction::Panic] {
            assert!(after(action, late).is_some());
        }
    }

    #[test]
    fn p3_one_that_falls_before_it_connects_counts() {
        let (config, now) = (Config::default(), Instant::now());
        let mut supervisor = Supervisor::default();
        assert!(!supervisor.look(false, &config, now), "nobody fell");
        supervisor.fell();
        for _ in 0..config.interface.max_restarts {
            assert!(supervisor.look(false, &config, now));
            falls(&mut supervisor);
        }
        assert!(!supervisor.look(false, &config, now));
        // Later it counts from the start.
        let window = config.interface.restart_window_secs;
        let later = now + Duration::from_secs(window.into());
        supervisor.fell();
        assert!(supervisor.look(false, &config, later));
    }

    #[test]
    fn p3_nobody_is_started_while_one_is_connected() {
        let (config, now) = (Config::default(), Instant::now());
        let mut supervisor = Supervisor::default();
        falls(&mut supervisor);
        assert!(!supervisor.look(true, &config, now));
        assert!(!supervisor.look(false, &config, now));
    }
}

//! The thread that looks after the inputs, and that of OSC.

use std::io::ErrorKind;
use std::net::{Ipv4Addr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, bounded, unbounded};
use fl_model::{ControlAction, ControlConfig, Strip};

use crate::midi::{Presses, travel};
use crate::{Event, Inputs, Order, Port, Status, osc};

/// How often inputs that come and go are looked for.
const LOOK: Duration = Duration::from_secs(1);
/// How long a message to learn is waited for.
const LEARN: Duration = Duration::from_secs(30);
/// Events that may wait. Nobody presses faster: more is a flood.
const QUEUE: usize = 256;
/// How often the thread of OSC looks whether it must end.
const PAUSE: Duration = Duration::from_millis(100);

/// What the threads share. None of them is the one of the sound.
#[derive(Default)]
struct Shared {
    config: ControlConfig,
    /// Until when the next press is only told (R62).
    learning: Option<Instant>,
}

type Common = Arc<Mutex<Shared>>;

fn lock(shared: &Common) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// It hears what the configuration says until it is dropped.
pub struct Control {
    shared: Common,
    wake: Option<Sender<()>>,
    events: Receiver<Event>,
    thread: Option<JoinHandle<()>>,
}

impl Control {
    pub fn spawn(config: &ControlConfig, inputs: Box<dyn Inputs>) -> std::io::Result<Self> {
        let shared = Common::default();
        lock(&shared).config = config.clone();
        let (wake, woken) = unbounded();
        let (send, events) = bounded(QUEUE);
        let common = shared.clone();
        let thread = std::thread::Builder::new()
            .name("fl-control".to_owned())
            .spawn(move || {
                // Some connections stay in the thread that opened them.
                let mut worker = Worker {
                    shared: common,
                    events: send,
                    inputs,
                    open: Vec::new(),
                    lost: Vec::new(),
                    osc: None,
                    told: Status::default(),
                };
                worker.run(&woken);
            })?;
        Ok(Self {
            shared,
            wake: Some(wake),
            events,
            thread: Some(thread),
        })
    }

    pub fn set_config(&self, config: &ControlConfig) {
        lock(&self.shared).config = config.clone();
        if let Some(wake) = &self.wake {
            let _ = wake.send(());
        }
    }

    /// The next press is told and does nothing (R62), or no longer.
    pub fn learn(&self, on: bool) {
        lock(&self.shared).learning = on.then(|| Instant::now() + LEARN);
    }

    pub fn events(&self) -> &Receiver<Event> {
        &self.events
    }
}

impl Drop for Control {
    fn drop(&mut self) {
        self.wake = None;
        // One that a system call holds is left behind.
        if self.thread.as_ref().is_some_and(JoinHandle::is_finished) {
            let _ = self.thread.take().map(JoinHandle::join);
        }
    }
}

struct Worker {
    shared: Common,
    events: Sender<Event>,
    inputs: Box<dyn Inputs>,
    /// Those that are heard.
    open: Vec<(Port, Box<dyn std::any::Any>)>,
    /// Those that the operator was told that are gone.
    lost: Vec<String>,
    osc: Option<Osc>,
    told: Status,
}

impl Worker {
    fn run(&mut self, woken: &Receiver<()>) {
        loop {
            let config = lock(&self.shared).config.clone();
            let osc_error = self.look_at_osc(&config);
            self.look_at_inputs(&config);
            let mut inputs: Vec<String> = self.open.iter().map(|(p, _)| p.name.clone()).collect();
            inputs.sort();
            let status = Status { inputs, osc_error };
            if status != self.told && self.events.try_send(Event::Status(status.clone())).is_ok() {
                self.told = status;
            }
            match woken.recv_timeout(LOOK) {
                Err(RecvTimeoutError::Disconnected) => return,
                Ok(()) | Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }

    fn look_at_inputs(&mut self, config: &ControlConfig) {
        if !config.midi {
            self.open.clear();
            self.lost.clear();
            return;
        }
        let ports = self.inputs.ports();
        let (open, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut self.open)
            .into_iter()
            .partition(|(port, _)| ports.contains(port));
        self.open = open;
        let before: Vec<String> = gone.into_iter().map(|(port, _)| port.name).collect();
        for port in ports {
            if self.open.iter().any(|(open, _)| *open == port) {
                continue;
            }
            let (shared, events) = (self.shared.clone(), self.events.clone());
            let mut presses = Presses::default();
            let heard = move |message: &[u8]| {
                // Always seen, so that it knows where every controller was.
                let press = presses.press(message);
                if let Some((trigger, to)) = travel(message)
                    && moved(&shared, &events, trigger, to)
                {
                    return;
                }
                if let Some(trigger) = press {
                    pressed(&shared, &events, trigger);
                }
            };
            match self.inputs.open(&port, Box::new(heard)) {
                Ok(connection) => {
                    tracing::info!(input = port.name, "an input is heard");
                    self.open.push((port, connection));
                }
                Err(error) => tracing::debug!(input = port.name, error, "an input is not heard"),
            }
        }
        for name in before {
            let is_back = self.open.iter().any(|(port, _)| port.name == name);
            if !is_back {
                tracing::warn!(input = name, "an input is gone");
                self.tell_input(name.clone(), true);
                self.lost.push(name);
            }
        }
        let (back, lost): (Vec<_>, Vec<_>) = std::mem::take(&mut self.lost)
            .into_iter()
            .partition(|name| self.open.iter().any(|(port, _)| port.name == *name));
        self.lost = lost;
        for name in back {
            self.tell_input(name, false);
        }
    }

    fn tell_input(&self, name: String, lost: bool) {
        let _ = self.events.try_send(Event::Input { name, lost });
    }

    /// Returns why it cannot be heard.
    fn look_at_osc(&mut self, config: &ControlConfig) -> Option<String> {
        let port = u16::try_from(config.osc_port).unwrap_or(u16::MAX);
        let wanted = config.osc.then_some((port, config.osc_network));
        if self.osc.as_ref().map(|osc| osc.place) == wanted
            && self.osc.as_ref().is_none_or(Osc::is_running)
        {
            return None;
        }
        self.osc = None;
        let place = wanted?;
        match Osc::spawn(place, self.events.clone()) {
            Ok(osc) => {
                self.osc = Some(osc);
                None
            }
            // It is tried again at the next look.
            Err(error) => Some(error.to_string()),
        }
    }
}

/// Whether the controller is the fader of an output (R164). Not while a
/// message is to be learnt.
fn moved(shared: &Common, events: &Sender<Event>, trigger: fl_model::Trigger, to: f32) -> bool {
    let at = Instant::now();
    let shared = lock(shared);
    if shared.learning.is_some_and(|until| at < until) {
        return false;
    }
    let Some(ControlAction::Level(place)) = shared.config.action_of(trigger) else {
        return false;
    };
    drop(shared);
    let change = Strip::Travel(to);
    let order = Order::Output { place, change };
    if events.try_send(Event::Order { order, at }).is_err() {
        tracing::warn!("orders arrive faster than they are attended to");
    }
    true
}

fn pressed(shared: &Common, events: &Sender<Event>, trigger: fl_model::Trigger) {
    let mut shared = lock(shared);
    let at = Instant::now();
    let learns = shared.learning.take().is_some_and(|until| at < until);
    let action = shared.config.action_of(trigger);
    drop(shared);
    let event = if learns {
        Event::Learnt(trigger)
    } else if let Some(action) = action {
        let order = Order::Do(action);
        Event::Order { order, at }
    } else {
        return;
    };
    if events.try_send(event).is_err() {
        tracing::warn!("orders arrive faster than they are attended to");
    }
}

struct Osc {
    /// Its port, and whether it hears the network.
    place: (u16, bool),
    ends: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Osc {
    fn spawn(place: (u16, bool), events: Sender<Event>) -> std::io::Result<Self> {
        let (port, network) = place;
        let address = match network {
            true => Ipv4Addr::UNSPECIFIED,
            false => Ipv4Addr::LOCALHOST,
        };
        let socket = UdpSocket::bind((address, port))?;
        socket.set_read_timeout(Some(PAUSE))?;
        let ends = Arc::new(AtomicBool::new(false));
        let end = ends.clone();
        let thread = std::thread::Builder::new()
            .name("fl-osc".to_owned())
            .spawn(move || hear(&socket, &end, &events))?;
        tracing::info!(port, network, "OSC is heard");
        Ok(Self {
            place,
            ends,
            thread: Some(thread),
        })
    }

    fn is_running(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }
}

impl Drop for Osc {
    /// The port is free after it.
    fn drop(&mut self) {
        self.ends.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn hear(socket: &UdpSocket, ends: &AtomicBool, events: &Sender<Event>) {
    // One byte more: what fills it was cut.
    let mut datagram = [0; osc::LONGEST + 1];
    while !ends.load(Ordering::Acquire) {
        let read = match socket.recv_from(&mut datagram) {
            Ok((read, _)) => read,
            Err(error) => {
                if !matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) {
                    // Such as one that says that nobody hears an answer.
                    tracing::debug!(%error, "OSC");
                    std::thread::sleep(Duration::from_millis(5));
                }
                continue;
            }
        };
        let at = Instant::now();
        for order in osc::orders(datagram.get(..read).unwrap_or_default()) {
            if events.try_send(Event::Order { order, at }).is_err() {
                tracing::warn!("orders arrive faster than they are attended to");
            }
        }
    }
}

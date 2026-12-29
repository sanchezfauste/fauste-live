//! Sends the messages of the show to other devices (spec of phase 10, §4).
//! One thread shares them out and never waits. Each destination has its own,
//! so one that hangs holds nobody else, and another looks for MIDI outputs.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, UdpSocket};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, bounded, never, select, unbounded};
use fl_model::{Address, ControlConfig, CueId, Destination, Fault, Message, Outgoing, Unsent};

use crate::{Outputs, Port, SendBytes, osc};

/// How often outputs that come and go are looked for.
const LOOK: Duration = Duration::from_secs(1);
/// One that could not leave before this is discarded (R132).
const LATE: Duration = Duration::from_secs(1);
/// Messages that may wait for a destination.
const QUEUE: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    NotSent {
        cue: CueId,
        to: String,
        why: Unsent,
    },
    /// The output of a destination was unplugged, or is there again (R135).
    Destination {
        name: String,
        lost: bool,
    },
    /// The MIDI outputs that are connected. They are looked for while a
    /// destination needs one.
    Outputs(Vec<String>),
}

/// It sends what arrives at its queue until it is dropped.
pub struct Outlet {
    configs: Sender<ControlConfig>,
    told: Receiver<Told>,
}

impl Outlet {
    pub fn spawn(
        config: &ControlConfig,
        outputs: Arc<dyn Outputs>,
        queue: Receiver<Outgoing>,
    ) -> std::io::Result<Self> {
        let (configs, changes) = unbounded();
        let (tell, told) = unbounded();
        let (wanted, wants) = unbounded();
        let (find, found) = unbounded();
        let looked = outputs.clone();
        thread("fl-outputs", move || look(&*looked, &wants, &find))?;
        let mut router = Router {
            config: ControlConfig::default(),
            outputs,
            wanted,
            ports: Vec::new(),
            names: Vec::new(),
            lines: Vec::new(),
            lost: Vec::new(),
            tell,
        };
        let config = config.clone();
        thread("fl-messages", move || {
            router.set_config(config);
            router.run(&queue, &changes, found);
        })?;
        Ok(Self { configs, told })
    }

    pub fn set_config(&self, config: &ControlConfig) {
        let _ = self.configs.send(config.clone());
    }

    pub fn told(&self) -> &Receiver<Told> {
        &self.told
    }
}

/// Nobody waits for it to end: a system call may hold it.
fn thread(name: &str, work: impl FnOnce() + Send + 'static) -> std::io::Result<()> {
    let thread = std::thread::Builder::new().name(name.to_owned());
    thread.spawn(work).map(drop)
}

/// Says which outputs there are, while they are wanted.
fn look(outputs: &dyn Outputs, wants: &Receiver<bool>, find: &Sender<Vec<Port>>) {
    let mut wanted = false;
    loop {
        match wants.recv_timeout(LOOK) {
            Ok(want) => wanted = want,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if wanted && find.send(outputs.ports()).is_err() {
            return;
        }
    }
}

/// The way to a destination.
struct Line {
    destination: Destination,
    /// `None`: it is not of MIDI.
    port: Option<Port>,
    queue: Sender<Outgoing>,
}

struct Router {
    config: ControlConfig,
    outputs: Arc<dyn Outputs>,
    wanted: Sender<bool>,
    ports: Vec<Port>,
    /// Those of the ports.
    names: Vec<String>,
    lines: Vec<Line>,
    /// The destinations that the operator was told that are gone.
    lost: Vec<String>,
    tell: Sender<Told>,
}

impl Router {
    fn run(
        &mut self,
        queue: &Receiver<Outgoing>,
        changes: &Receiver<ControlConfig>,
        mut found: Receiver<Vec<Port>>,
    ) {
        loop {
            select! {
                recv(queue) -> outgoing => match outgoing {
                    Ok(outgoing) => self.share(outgoing),
                    Err(_) => return,
                },
                recv(changes) -> config => match config {
                    Ok(config) => self.set_config(config),
                    Err(_) => return,
                },
                recv(found) -> ports => match ports {
                    Ok(ports) => self.set_ports(ports),
                    Err(_) => {
                        tracing::error!("MIDI outputs are no longer looked for");
                        found = never();
                    }
                },
            }
        }
    }

    fn set_config(&mut self, config: ControlConfig) {
        self.config = config;
        let mut destinations = self.config.destinations.iter();
        let midi = destinations.any(|d| matches!(d.address, Address::Midi { .. }));
        let _ = self.wanted.send(midi);
        self.arrange();
    }

    fn set_ports(&mut self, ports: Vec<Port>) {
        if ports == self.ports {
            return;
        }
        self.ports = ports;
        let mut names: Vec<String> = self.ports.iter().map(|port| port.name.clone()).collect();
        names.sort();
        names.dedup();
        if names != self.names {
            self.names.clone_from(&names);
            let _ = self.tell.send(Told::Outputs(names));
        }
        self.arrange();
    }

    /// A line for each destination that can be reached.
    fn arrange(&mut self) {
        let mut before = std::mem::take(&mut self.lines);
        for destination in &self.config.destinations {
            let port = match &destination.address {
                Address::Midi { port: name } => {
                    let port = self.ports.iter().find(|port| port.name == *name);
                    let had = before.iter().any(|line| line.destination == *destination);
                    if port.is_none() && had && !self.lost.contains(&destination.name) {
                        tracing::warn!(destination.name, "a destination is gone");
                        self.lost.push(destination.name.clone());
                        let name = destination.name.clone();
                        let _ = self.tell.send(Told::Destination { name, lost: true });
                    }
                    let Some(port) = port else { continue };
                    Some(port.clone())
                }
                Address::Osc { .. } => None,
            };
            let same = |line: &Line| line.destination == *destination && line.port == port;
            if let Some(at) = before.iter().position(same) {
                self.lines.push(before.swap_remove(at));
            } else if let Some(line) = self.open(destination, port) {
                self.lines.push(line);
            }
        }
        let destinations = &self.config.destinations;
        let lines = &self.lines;
        let tell = &self.tell;
        self.lost.retain(|name| {
            if lines.iter().any(|line| line.destination.name == *name) {
                let name = name.clone();
                let _ = tell.send(Told::Destination { name, lost: false });
                return false;
            }
            destinations.iter().any(|d| d.name == *name)
        });
    }

    fn open(&self, destination: &Destination, port: Option<Port>) -> Option<Line> {
        let (queue, waiting) = bounded(QUEUE);
        let work = Work {
            address: destination.address.clone(),
            port: port.clone(),
            outputs: self.outputs.clone(),
            tell: self.tell.clone(),
        };
        let opened = thread("fl-message-out", move || work.run(&waiting));
        if let Err(error) = opened {
            tracing::error!(%error, "a destination has no thread");
            return None;
        }
        Some(Line {
            destination: destination.clone(),
            port,
            queue,
        })
    }

    fn share(&self, outgoing: Outgoing) {
        let (cue, to) = (outgoing.cue, outgoing.message.to.clone());
        let line = outgoing
            .message
            .way(&self.config, &self.names)
            .and_then(|found| {
                let mut lines = self.lines.iter();
                let line = lines.find(|line| line.destination == *found);
                line.ok_or(Fault::Unreachable)
            });
        let why = match line {
            Ok(line) if line.queue.try_send(outgoing).is_ok() => return,
            Ok(_) => Unsent::Late,
            Err(fault) => Unsent::Fault(fault),
        };
        not_sent(&self.tell, cue, to, why);
    }
}

fn not_sent(tell: &Sender<Told>, cue: CueId, to: String, why: Unsent) {
    tracing::warn!(?cue, to, ?why, "a message is not sent");
    let _ = tell.send(Told::NotSent { cue, to, why });
}

/// What the thread of a destination needs.
struct Work {
    address: Address,
    port: Option<Port>,
    outputs: Arc<dyn Outputs>,
    tell: Sender<Told>,
}

impl Work {
    fn run(&self, queue: &Receiver<Outgoing>) {
        // Before the first one, so that it does not wait for it.
        let mut way = self.open().ok();
        for outgoing in queue {
            let why = if outgoing.at.elapsed() > LATE {
                Unsent::Late
            } else if let Some(bytes) = wire(&outgoing.message.message) {
                let sent = self.send(&mut way, &bytes).or_else(|_| {
                    // What was open may be of a device that was restarted.
                    way = None;
                    self.send(&mut way, &bytes)
                });
                match sent {
                    Ok(()) => {
                        let after = Instant::now().duration_since(outgoing.at);
                        tracing::info!(to = outgoing.message.to, ?after, "a message is sent");
                        continue;
                    }
                    Err(error) => Unsent::Failed(error),
                }
            } else {
                Unsent::Fault(Fault::Malformed)
            };
            not_sent(&self.tell, outgoing.cue, outgoing.message.to, why);
        }
    }

    fn send(&self, way: &mut Option<SendBytes>, bytes: &[u8]) -> Result<(), String> {
        let send = match way {
            Some(send) => send,
            None => way.insert(self.open()?),
        };
        send(bytes)
    }

    fn open(&self) -> Result<SendBytes, String> {
        if let Some(port) = &self.port {
            return self.outputs.open(port);
        }
        let to = self.address.socket().ok_or("it is not an address")?;
        let any: IpAddr = match to.0 {
            IpAddr::V4(_) => Ipv4Addr::UNSPECIFIED.into(),
            IpAddr::V6(_) => Ipv6Addr::UNSPECIFIED.into(),
        };
        let socket = UdpSocket::bind((any, 0)).map_err(|e| e.to_string())?;
        // An address may be that of all the devices of the network.
        let _ = socket.set_broadcast(true);
        Ok(Box::new(move |bytes| {
            let sent = socket.send_to(bytes, to);
            sent.map(drop).map_err(|e| e.to_string())
        }))
    }
}

fn wire(message: &Message) -> Option<Vec<u8>> {
    match message {
        Message::Midi(message) => message.bytes(),
        Message::Osc { address, arguments } => osc::datagram(address, arguments),
    }
}

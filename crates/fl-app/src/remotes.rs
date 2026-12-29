//! The devices that control this one (R66 to R69), for the host.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, never};
use fl_link::remote::{Code, RemoteEvent, RemoteServer, addresses};
use fl_link::{LinkNotice, RemoteStatus, ToInterface};
use fl_model::RemoteConfig;

/// How often a port that was busy is tried again, and the addresses of the
/// computer are read.
const AGAIN: Duration = Duration::from_secs(2);

pub struct Remotes {
    folder: PathBuf,
    config: RemoteConfig,
    server: Option<RemoteServer>,
    code: Option<Code>,
    error: Option<String>,
    looked: Option<Instant>,
    told: RemoteStatus,
}

/// What a device is told of all that the window is.
fn is_for_devices(message: &ToInterface) -> bool {
    match message {
        // Who controls it is for the operator of this computer.
        ToInterface::Notice(LinkNotice::Device { .. }) => false,
        ToInterface::Show(_)
        | ToInterface::State(_)
        | ToInterface::Files(_)
        | ToInterface::Projection(_)
        | ToInterface::MidiOutputs(_)
        | ToInterface::Notice(_)
        | ToInterface::Config(_) => true,
        _ => false,
    }
}

impl Remotes {
    pub fn new(folder: PathBuf, config: &RemoteConfig) -> Self {
        Self {
            folder,
            config: config.clone(),
            server: None,
            code: None,
            error: None,
            looked: None,
            told: RemoteStatus::default(),
        }
    }

    pub fn set_config(&mut self, config: &RemoteConfig) {
        if *config != self.config {
            self.config = config.clone();
            self.stop();
        }
    }

    /// Another code, with everybody out (R66).
    pub fn renew(&mut self) {
        self.stop();
        if let Err(error) = Code::renew(&self.folder) {
            tracing::error!(%error, "there is no new code");
        }
    }

    fn stop(&mut self) {
        self.server = None;
        self.code = None;
        self.error = None;
        self.looked = None;
    }

    pub fn events(&self) -> Receiver<RemoteEvent> {
        self.server
            .as_ref()
            .map_or_else(never, |server| server.events().clone())
    }

    /// Opens the door when it must be open. Returns what changed.
    pub fn look(&mut self) -> Option<RemoteStatus> {
        let is_time = self.looked.is_none_or(|at| at.elapsed() >= AGAIN);
        if is_time {
            self.looked = Some(Instant::now());
            if self.config.on && self.server.is_none() {
                self.start();
            }
        }
        let status = RemoteStatus {
            addresses: match (self.config.on, is_time) {
                (false, _) => Vec::new(),
                (true, true) => addresses(),
                (true, false) => self.told.addresses.clone(),
            },
            code: self.code.clone(),
            error: self.error.clone(),
            devices: self
                .server
                .as_ref()
                .map(RemoteServer::names)
                .unwrap_or_default(),
        };
        if status == self.told {
            return None;
        }
        self.told = status.clone();
        Some(status)
    }

    fn start(&mut self) {
        let port = u16::try_from(self.config.port).unwrap_or(u16::MAX);
        let most = self.config.devices as usize;
        let started = Code::of(&self.folder).and_then(|code| {
            let server = RemoteServer::start(port, code.clone(), &device_name(), most)?;
            Ok((server, code))
        });
        match started {
            Ok((server, code)) => {
                self.server = Some(server);
                self.code = Some(code);
                self.error = None;
            }
            Err(error) => {
                if self.error.is_none() {
                    tracing::warn!(%error, port, "other devices cannot enter");
                }
                self.error = Some(error.to_string());
            }
        }
    }

    pub fn status(&self) -> &RemoteStatus {
        &self.told
    }

    pub fn send(&self, message: &ToInterface) {
        if let Some(server) = &self.server
            && is_for_devices(message)
        {
            server.send(message);
        }
    }

    pub fn send_to(&self, id: u64, message: ToInterface) {
        if let Some(server) = &self.server {
            server.send_to(id, message);
        }
    }
}

/// How the operator knows this device.
pub fn device_name() -> String {
    let name = if cfg!(target_os = "android") {
        None
    } else {
        std::env::var("COMPUTERNAME").ok().or_else(|| {
            let name = std::fs::read_to_string("/etc/hostname").ok()?;
            Some(name.trim().to_owned()).filter(|name| !name.is_empty())
        })
    };
    name.unwrap_or_else(|| {
        match std::env::consts::OS {
            "android" => "Android",
            "macos" => "Mac",
            _ => "Fauste Live",
        }
        .to_owned()
    })
}

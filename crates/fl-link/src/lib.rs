//! The connection between the engine and the interface (spec §3.2). It is
//! local to the computer and the user, and the engine never waits for it.
//! [`remote`] is the one with other devices.
#![deny(clippy::indexing_slicing)]

mod client;
mod endpoint;
pub mod frame;
mod message;
mod outbox;
mod private;
pub mod remote;
mod server;

pub use client::{Client, ConnectError};
pub use endpoint::endpoint_file;
pub use message::{
    Bye, Device, FileInfo, Kind, LinkNotice, ProjectionStatus, Refusal, RemoteStatus, ShowFile,
    ShowView, Stamp, ToEngine, ToInterface, VERSION, asked,
};
pub use server::{Server, ServerEvent};

/// Reads a message as either side does, for the fuzzing of `fuzz/`.
#[doc(hidden)]
pub fn read_any(bytes: &[u8]) {
    let _ = frame::read::<ToEngine>(bytes);
    let _ = frame::read::<ToInterface>(bytes);
    remote::read_any(bytes);
}

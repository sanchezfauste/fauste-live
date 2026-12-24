//! The connection between the engine and the interface (spec §3.2). It is
//! local to the computer and the user, and the engine never waits for it.
#![deny(clippy::indexing_slicing)]

mod client;
mod endpoint;
mod frame;
mod message;
mod server;

pub use client::{Client, ConnectError};
pub use endpoint::endpoint_file;
pub use message::{
    Bye, Device, FileInfo, Kind, LinkNotice, Refusal, ShowView, ToEngine, ToInterface, VERSION,
    asked,
};
pub use server::{Server, ServerEvent};

/// Reads a message as either side does, for the fuzzing of `fuzz/`.
#[doc(hidden)]
pub fn read_any(bytes: &[u8]) {
    let _ = frame::read::<ToEngine>(bytes);
    let _ = frame::read::<ToInterface>(bytes);
}

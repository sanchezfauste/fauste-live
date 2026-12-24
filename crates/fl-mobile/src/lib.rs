//! Fauste Live on Android (spec §3.4). The engine lives in a service with a
//! process of its own (`engine`), and the window in the process of the
//! activity (`window`): this library is loaded by both. What does not touch
//! the system builds and is tested anywhere.
#![deny(clippy::indexing_slicing)]

pub mod ime;
pub mod insets;

#[cfg(target_os = "android")]
mod engine;
#[cfg(target_os = "android")]
mod window;

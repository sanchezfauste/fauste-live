//! The processes of Fauste Live (spec §3.2).
#![deny(clippy::indexing_slicing)]

pub mod audio;
mod awake;
pub mod console;
mod files;
pub mod host;
pub mod launch;
pub mod logging;
pub mod outside;
#[cfg(not(target_os = "android"))]
pub mod projector;
mod record;
mod remotes;
mod report;
pub mod shapes;
#[cfg(not(target_os = "android"))]
mod stage;
pub mod ui;

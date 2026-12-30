//! Plays the show of `fl-model` on real devices (spec §3.3, §5).
#![deny(clippy::indexing_slicing)]

mod bus;
pub mod clip;
pub mod director;
pub mod engine;
mod join;
pub mod listen;
pub mod mixer;
pub mod reader;
mod repeat;
pub mod sound;
pub mod tone;
pub mod whole;

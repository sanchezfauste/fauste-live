//! The integration tests of `fl-engine`, gathered in one binary.
#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]

mod at_go;
mod chains;
mod clock;
mod director;
mod duck;
mod engine;
mod files;
mod in_order;
mod listen;
mod load;
mod lost;
mod messages;
mod mixer;
mod pause;
mod reader;
mod repeat;
mod route;
mod screen;
mod support;
mod tone;

// It only acts inside `assert_no_alloc` blocks, and is not there in a release.
#[cfg(debug_assertions)]
#[global_allocator]
static ALLOCATOR: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;

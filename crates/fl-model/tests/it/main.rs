//! The integration tests of `fl-model`, gathered in one binary. A test of a
//! rule of the spec (§4) carries its number.
#![allow(clippy::expect_used, clippy::indexing_slicing, clippy::unwrap_used)]

mod at_go;
mod chains;
mod channels;
mod check;
mod clock;
mod duck;
mod editing;
mod go;
mod groups;
mod in_order;
mod invariants;
mod jumps;
mod message;
mod off;
mod panel;
mod part;
mod patch;
mod pause;
mod preparing;
mod rehearsal;
mod repeat;
mod route;
mod scenes;
mod screen;
mod show;
mod stops;
mod strip;
mod support;

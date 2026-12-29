//! The integration tests of `fl-control`, gathered in one binary. A test of a
//! rule of the spec (§4.17) carries its number.
#![allow(clippy::expect_used, clippy::indexing_slicing, clippy::unwrap_used)]

mod midi;
mod osc;
mod outlet;
mod worker;

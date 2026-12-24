#![no_main]
//! Any bytes read as a message of the link must be read or refused without
//! panicking.

libfuzzer_sys::fuzz_target!(|data: &[u8]| fl_link::read_any(data));

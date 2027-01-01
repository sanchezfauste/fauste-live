//! The window (spec §7). [`screen::Screen`] draws what is known and says what
//! the operator asks for, with no process or socket, so that the tests drive
//! it. [`window`] joins it to the engine and to the window library.

pub mod about;
mod cards;
mod check;
mod clocks;
mod compact;
mod controls;
mod editor;
mod fader;
mod find;
mod floating;
pub mod i18n;
pub(crate) mod keys;
mod list;
pub mod media;
mod messages;
mod meters;
mod mixer;
mod notices;
mod outputs;
mod pages;
mod panel;
mod part;
mod portable;
mod propose;
mod remote;
pub mod ruler;
pub mod screen;
mod settings;
mod settings_of;
mod several;
pub mod shape;
mod sheet;
mod shows;
mod signs;
mod sounding;
pub mod system;
pub mod theme;
pub mod view;
mod widgets;
pub mod window;

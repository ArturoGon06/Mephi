#![doc = include_str!("../README.md")]
pub mod asm;
mod constants;
pub mod error;
pub mod event;
#[path = "ffi.rs"]
mod raw;
/// Compatibility exports for callers using the original module.
pub mod ffi {
    pub use crate::{event::*, keyboard::*, mouse::*, raw::*, terminal::*};
}
pub mod keyboard;
pub mod mouse;
pub mod terminal;
pub use error::MError;
pub use ffi::*;
#[cfg(test)]
mod tests;

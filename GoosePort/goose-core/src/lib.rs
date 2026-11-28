//! Goose simulation core. Pure logic: no windows, no audio, no OS input.
//! The C++ host feeds `InputState` in and renders/handles what comes out.

mod config;
mod ffi;
pub mod log;
pub mod modloader;
mod rng;
pub mod sim;

pub use ffi::FrameOutput;
pub use sim::Goose;

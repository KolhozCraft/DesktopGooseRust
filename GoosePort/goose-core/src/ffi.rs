//! C ABI used by the C++ host. Keep in sync with host/goose.h.

use crate::sim::Goose;
use goose_sdk::{DrawCmd, Event, InputState};
use std::ffi::{c_char, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;

#[repr(C)]
pub struct FrameOutput {
    pub cmds: *const DrawCmd,
    pub n_cmds: usize,
    pub evs: *const Event,
    pub n_evs: usize,
}

const EMPTY: FrameOutput = FrameOutput { cmds: std::ptr::null(), n_cmds: 0, evs: std::ptr::null(), n_evs: 0 };

/// `base_dir`: folder with config.goos, mods/ and Assets/ (UTF-8).
#[no_mangle]
pub unsafe extern "C" fn goose_create(base_dir: *const c_char) -> *mut Goose {
    let dir = if base_dir.is_null() { PathBuf::from(".") } else { PathBuf::from(CStr::from_ptr(base_dir).to_string_lossy().into_owned()) };
    match catch_unwind(|| Box::into_raw(Box::new(Goose::new(&dir)))) {
        Ok(p) => p,
        Err(_) => std::ptr::null_mut(),
    }
}

/// The returned pointers stay valid until the next `goose_tick` / `goose_destroy`.
#[no_mangle]
pub unsafe extern "C" fn goose_tick(g: *mut Goose, input: *const InputState) -> FrameOutput {
    if g.is_null() || input.is_null() { return EMPTY; }
    let g = &mut *g;
    let inp = *input;
    match catch_unwind(AssertUnwindSafe(|| g.tick(&inp))) {
        Ok(()) => FrameOutput { cmds: g.draws.as_ptr(), n_cmds: g.draws.len(), evs: g.events.as_ptr(), n_evs: g.events.len() },
        Err(_) => EMPTY,
    }
}

#[no_mangle]
pub unsafe extern "C" fn goose_destroy(g: *mut Goose) {
    if !g.is_null() { drop(Box::from_raw(g)); }
}

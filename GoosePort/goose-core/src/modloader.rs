//! Loads `mods/*.dll` (Rust or C++), checks version + declared language,
//! and ticks them every frame.

use crate::{log, rng};
use goose_sdk::*;
use std::ffi::{c_char, c_void, CStr};
use std::path::{Path, PathBuf};

#[cfg(windows)]
mod sys {
    use std::ffi::{c_char, c_void};
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(p: *const u16) -> *mut c_void;
        fn GetProcAddress(h: *mut c_void, n: *const c_char) -> *mut c_void;
        fn FreeLibrary(h: *mut c_void) -> i32;
    }
    pub const EXT: &str = "dll";
    pub unsafe fn open(path: &Path) -> *mut c_void {
        let w: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        LoadLibraryW(w.as_ptr())
    }
    pub unsafe fn sym(h: *mut c_void, n: *const c_char) -> *mut c_void { GetProcAddress(h, n) }
    pub unsafe fn close(h: *mut c_void) { FreeLibrary(h); }
}

#[cfg(unix)]
mod sys {
    use std::ffi::{c_char, c_void, CString};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    #[link(name = "dl")]
    extern "C" {
        fn dlopen(p: *const c_char, flags: i32) -> *mut c_void;
        fn dlsym(h: *mut c_void, n: *const c_char) -> *mut c_void;
        fn dlclose(h: *mut c_void) -> i32;
    }
    pub const EXT: &str = "so";
    pub unsafe fn open(path: &Path) -> *mut c_void {
        match CString::new(path.as_os_str().as_bytes()) {
            Ok(c) => dlopen(c.as_ptr(), 2),
            Err(_) => std::ptr::null_mut(),
        }
    }
    pub unsafe fn sym(h: *mut c_void, n: *const c_char) -> *mut c_void { dlsym(h, n) }
    pub unsafe fn close(h: *mut c_void) { dlclose(h); }
}

extern "C" fn host_log(level: i32, msg: *const c_char) {
    if msg.is_null() { return; }
    let s = unsafe { CStr::from_ptr(msg) }.to_string_lossy();
    log::write(level, &format!("[mod] {s}"));
}
extern "C" fn host_rand() -> f32 { rng::shared_f32() }

static HOST_API: HostApi = HostApi { api_version: API_VERSION, log: host_log, rand01: host_rand };

pub struct LoadedMod {
    handle: *mut c_void,
    vt: &'static ModVTable,
    pub name: String,
    pub lang: u32,
}

impl Drop for LoadedMod {
    fn drop(&mut self) {
        if let Some(f) = self.vt.on_unload { f(); }
        unsafe { sys::close(self.handle) };
    }
}

#[derive(Default)]
pub struct ModHost {
    mods: Vec<LoadedMod>,
}

/// Where mod output goes during one tick.
pub struct Sink<'a> {
    pub draws: &'a mut Vec<DrawCmd>,
    pub events: &'a mut Vec<Event>,
    pub commands: Vec<Command>,
}

extern "C" fn emit_draw(h: *mut c_void, c: *const DrawCmd) {
    let s = unsafe { &mut *(h as *mut Sink) };
    s.draws.push(unsafe { *c });
}
extern "C" fn emit_event(h: *mut c_void, e: *const Event) {
    let s = unsafe { &mut *(h as *mut Sink) };
    s.events.push(unsafe { *e });
}
extern "C" fn emit_command(h: *mut c_void, c: *const Command) {
    let s = unsafe { &mut *(h as *mut Sink) };
    s.commands.push(unsafe { *c });
}

fn lang_name(l: u32) -> Option<&'static str> {
    match l { lang::RUST => Some("Rust"), lang::CPP => Some("C++"), _ => None }
}

impl ModHost {
    pub fn load_dir(dir: &Path) -> ModHost {
        let mut host = ModHost::default();
        let Ok(rd) = std::fs::read_dir(dir) else {
            log::write(0, &format!("no mods dir: {}", dir.display()));
            return host;
        };
        let mut paths: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().map_or(false, |e| e.eq_ignore_ascii_case(sys::EXT)))
            .collect();
        paths.sort();
        for p in paths {
            match unsafe { Self::load_one(&p) } {
                Ok(m) => {
                    log::write(0, &format!("loaded mod '{}' [{}] from {}", m.name, lang_name(m.lang).unwrap_or("?"), p.display()));
                    host.mods.push(m);
                }
                Err(e) => log::write(2, &format!("mod {} rejected: {e}", p.display())),
            }
        }
        host
    }

    unsafe fn load_one(path: &Path) -> Result<LoadedMod, String> {
        let handle = sys::open(path);
        if handle.is_null() {
            return Err("LoadLibrary failed".into());
        }
        let fail = |msg: String| { sys::close(handle); Err(msg) };
        let sym = sys::sym(handle, MOD_ENTRY_SYMBOL.as_ptr() as *const c_char);
        if sym.is_null() {
            return fail("missing export `goose_mod_entry`".into());
        }
        let entry: ModEntryFn = std::mem::transmute(sym);
        let vt = entry();
        if vt.is_null() {
            return fail("goose_mod_entry returned null".into());
        }
        let vt: &'static ModVTable = &*vt;
        if vt.api_version != API_VERSION {
            return fail(format!("api version {} != host {}", vt.api_version, API_VERSION));
        }
        // The language must be declared explicitly by the mod.
        if lang_name(vt.lang).is_none() {
            return fail(format!("undeclared/unknown language id {}", vt.lang));
        }
        let name = if vt.name.is_null() {
            path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
        } else {
            CStr::from_ptr(vt.name).to_string_lossy().into_owned()
        };
        if let Some(f) = vt.on_load { f(&HOST_API); }
        Ok(LoadedMod { handle, vt, name, lang: vt.lang })
    }

    pub fn count(&self) -> usize { self.mods.len() }

    pub fn tick(&self, ctx: &mut TickCtx, sink: &mut Sink) {
        ctx.host = sink as *mut Sink as *mut c_void;
        ctx.emit_draw = emit_draw;
        ctx.emit_event = emit_event;
        ctx.emit_command = emit_command;
        for m in &self.mods {
            if let Some(f) = m.vt.on_tick { f(ctx); }
        }
    }
}

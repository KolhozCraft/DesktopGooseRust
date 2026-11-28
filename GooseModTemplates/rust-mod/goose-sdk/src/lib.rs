//! goose-sdk: everything a mod (and the host core) needs to talk to each other.
//!
//! The boundary is a plain C ABI, so a mod may be written in Rust (this crate)
//! or C++ (`sdk-cpp/goose_mod.h`) and built with any compiler version. Never pass `String`, `Vec`, `Box`, trait
//! objects etc. across it - only `#[repr(C)]` types from this crate.

use std::ffi::{c_char, c_void, CString};
use std::ops::{Add, Mul, Sub};
use std::sync::atomic::{AtomicPtr, Ordering};

/// Bump on any breaking change of the structs below.
pub const API_VERSION: u32 = 2;

// ---------------------------------------------------------------- math ----

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };
    pub const fn new(x: f32, y: f32) -> Self {
        Vec2 { x, y }
    }
    pub fn len(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    pub fn dist(self, o: Vec2) -> f32 {
        (self - o).len()
    }
    pub fn norm(self) -> Vec2 {
        let l = self.len();
        if l < 1e-6 { Vec2::ZERO } else { self * (1.0 / l) }
    }
    pub fn lerp(self, o: Vec2, t: f32) -> Vec2 {
        self + (o - self) * t
    }
}
impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 { Vec2::new(self.x + o.x, self.y + o.y) }
}
impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, o: Vec2) -> Vec2 { Vec2::new(self.x - o.x, self.y - o.y) }
}
impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f32) -> Vec2 { Vec2::new(self.x * k, self.y * k) }
}

// ------------------------------------------------------- enums as u32 ----

/// `DrawCmd::kind`
pub mod draw {
    /// filled ellipse: a = center, b = radii
    pub const ELLIPSE: u32 = 0;
    /// round-capped line: a -> b, `width`
    pub const LINE: u32 = 1;
    /// filled rect: a = top-left, b = size
    pub const RECT: u32 = 2;
    /// ellipse filled with the goose's dithered shadow pattern: a = center, b = radii
    pub const SHADOW: u32 = 3;
    /// the "hold ESC to evict goose" bar: a.y = y offset, b.x = progress 0..1, width = alpha 0..1
    pub const QUIT_BAR: u32 = 4;
}
/// `Event::kind`
pub mod ev {
    /// play a sound, `id` = `snd::*`
    pub const SOUND: u32 = 0;
    /// move the OS cursor to `pos` (screen px)
    pub const SET_CURSOR: u32 = 1;
    /// ask the host to exit
    pub const QUIT: u32 = 2;
    /// confine the OS cursor to the rect (pos, size). Sent every frame while active;
    /// the host releases the clip on the first frame without it.
    pub const CLIP_CURSOR: u32 = 3;
    /// open a popup window, `id` = `win::*`
    pub const WINDOW_SHOW: u32 = 4;
    /// move the most recently opened popup window to `pos` (topmost)
    pub const WINDOW_MOVE: u32 = 5;
    /// bring the overlay to the foreground
    pub const FOCUS: u32 = 6;
}
/// `Event::id` for `ev::WINDOW_SHOW`
pub mod win {
    pub const IMAGE: i32 = 0;
    pub const NOTEPAD: i32 = 1;
    pub const DONATE: i32 = 2;
}
pub mod snd {
    pub const HONK: i32 = 0;
    pub const BITE: i32 = 1;
    pub const PAT: i32 = 2;
    pub const MUD: i32 = 3;
}
/// `ModVTable::lang` - every mod must declare which language it was written in.
pub mod lang {
    pub const RUST: u32 = 0;
    pub const CPP: u32 = 1;
}
/// `GooseView::task` / `Command::id` (same order as the original game's enum)
pub mod task {
    pub const WANDER: i32 = 0;
    pub const NAB_MOUSE: i32 = 1;
    pub const COLLECT_MEME: i32 = 2;
    pub const COLLECT_NOTEPAD: i32 = 3;
    pub const COLLECT_DONATE: i32 = 4;
    /// internal: a window-collecting task in progress (do not force)
    pub const COLLECT_ACTIVE: i32 = 5;
    pub const TRACK_MUD: i32 = 6;
}
/// `Command::kind`
pub mod cmd {
    /// `value` = multiplier on the goose's walking speed
    pub const SET_SPEED_MUL: u32 = 0;
    /// `id` = `task::*`
    pub const FORCE_TASK: u32 = 1;
}

// ------------------------------------------------------------ structs ----

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct InputState {
    pub dt: f32,
    /// seconds since the host started (monotonic)
    pub time: f32,
    pub cursor: Vec2,
    pub lmb_down: u8,
    /// nonzero while ESC is held (GetAsyncKeyState != 0)
    pub esc_down: u8,
    /// nonzero if the user closed one of the goose's popup windows since last frame
    pub window_closed: u8,
    pub _pad: u8,
    /// work-area size of the primary monitor (the overlay covers exactly this)
    pub screen_w: i32,
    pub screen_h: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct DrawCmd {
    pub kind: u32,
    pub id: i32,
    pub a: Vec2,
    pub b: Vec2,
    pub width: f32,
    /// 0xAARRGGBB, straight (non-premultiplied) alpha
    pub argb: u32,
}
impl DrawCmd {
    pub fn ellipse(center: Vec2, radii: Vec2, argb: u32) -> Self {
        DrawCmd { kind: draw::ELLIPSE, id: 0, a: center, b: radii, width: 0.0, argb }
    }
    pub fn line(a: Vec2, b: Vec2, width: f32, argb: u32) -> Self {
        DrawCmd { kind: draw::LINE, id: 0, a, b, width, argb }
    }
    pub fn rect(pos: Vec2, size: Vec2, argb: u32) -> Self {
        DrawCmd { kind: draw::RECT, id: 0, a: pos, b: size, width: 0.0, argb }
    }
    pub fn shadow(center: Vec2, radii: Vec2) -> Self {
        DrawCmd { kind: draw::SHADOW, id: 0, a: center, b: radii, width: 0.0, argb: 0 }
    }
    pub fn quit_bar(y: f32, progress: f32, alpha: f32) -> Self {
        DrawCmd { kind: draw::QUIT_BAR, id: 0, a: Vec2::new(0.0, y), b: Vec2::new(progress, 0.0), width: alpha, argb: 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub kind: u32,
    pub id: i32,
    pub pos: Vec2,
    pub size: Vec2,
}
impl Event {
    const fn mk(kind: u32, id: i32, pos: Vec2, size: Vec2) -> Self { Event { kind, id, pos, size } }
    pub fn sound(id: i32) -> Self { Self::mk(ev::SOUND, id, Vec2::ZERO, Vec2::ZERO) }
    pub fn set_cursor(pos: Vec2) -> Self { Self::mk(ev::SET_CURSOR, 0, pos, Vec2::ZERO) }
    pub fn quit() -> Self { Self::mk(ev::QUIT, 0, Vec2::ZERO, Vec2::ZERO) }
    pub fn clip_cursor(pos: Vec2, size: Vec2) -> Self { Self::mk(ev::CLIP_CURSOR, 0, pos, size) }
    pub fn window_show(kind: i32) -> Self { Self::mk(ev::WINDOW_SHOW, kind, Vec2::ZERO, Vec2::ZERO) }
    pub fn window_move(pos: Vec2) -> Self { Self::mk(ev::WINDOW_MOVE, 0, pos, Vec2::ZERO) }
    pub fn focus() -> Self { Self::mk(ev::FOCUS, 0, Vec2::ZERO, Vec2::ZERO) }
}

/// A request from a mod to the goose AI. Applied after all mods have ticked.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Command {
    pub kind: u32,
    pub id: i32,
    pub value: f32,
}

/// Read-only snapshot of the goose handed to mods every tick.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct GooseView {
    /// feet/ground position of the goose
    pub pos: Vec2,
    /// end of the beak base (the original's `head2EndPoint`)
    pub head: Vec2,
    /// back of the head (the original's `neckHeadPoint`)
    pub neck_head: Vec2,
    pub vel: Vec2,
    /// heading in degrees (0 = right, 90 = down), as in the original
    pub direction: f32,
    pub task: i32,
    pub speed_mul: f32,
}

/// Functions the host offers to a mod, passed once to `on_load`.
#[repr(C)]
pub struct HostApi {
    pub api_version: u32,
    /// level: 0 = info, 1 = warn, 2 = error
    pub log: extern "C" fn(level: i32, msg: *const c_char),
    pub rand01: extern "C" fn() -> f32,
}

/// Per-frame context (once per rendered frame). Valid only for the duration of the `on_tick` call.
#[repr(C)]
pub struct TickCtx {
    pub dt: f32,
    pub time: f32,
    pub goose: GooseView,
    pub input: InputState,
    pub host: *mut c_void,
    pub emit_draw: extern "C" fn(*mut c_void, *const DrawCmd),
    pub emit_event: extern "C" fn(*mut c_void, *const Event),
    pub emit_command: extern "C" fn(*mut c_void, *const Command),
}
impl TickCtx {
    /// Draw on top of the goose (mods render after the core does).
    pub fn draw(&self, c: DrawCmd) { (self.emit_draw)(self.host, &c) }
    pub fn event(&self, e: Event) { (self.emit_event)(self.host, &e) }
    pub fn command(&self, c: Command) { (self.emit_command)(self.host, &c) }
}

/// What a mod DLL exports (through `goose_mod_entry`).
#[repr(C)]
pub struct ModVTable {
    pub api_version: u32,
    /// `lang::RUST` or `lang::CPP` (mods may be written in either)
    pub lang: u32,
    /// NUL-terminated UTF-8
    pub name: *const c_char,
    pub on_load: Option<extern "C" fn(*const HostApi)>,
    pub on_tick: Option<extern "C" fn(*const TickCtx)>,
    pub on_unload: Option<extern "C" fn()>,
}
unsafe impl Sync for ModVTable {}

/// Symbol the host looks up in every `mods/*.dll`.
pub type ModEntryFn = unsafe extern "C" fn() -> *const ModVTable;
pub const MOD_ENTRY_SYMBOL: &str = "goose_mod_entry\0";

// ------------------------------------------------- mod-side conveniences ----

static HOST: AtomicPtr<HostApi> = AtomicPtr::new(std::ptr::null_mut());

#[doc(hidden)]
pub fn __set_host(p: *const HostApi) {
    HOST.store(p as *mut HostApi, Ordering::Release);
}

/// Log into the host's `goose.log`. No-op before `on_load`.
pub fn log(level: i32, msg: &str) {
    let p = HOST.load(Ordering::Acquire);
    if p.is_null() {
        return;
    }
    if let Ok(c) = CString::new(msg) {
        unsafe { ((*p).log)(level, c.as_ptr()) }
    }
}

/// Uniform random in [0, 1) from the host's RNG.
pub fn rand01() -> f32 {
    let p = HOST.load(Ordering::Acquire);
    if p.is_null() { 0.5 } else { unsafe { ((*p).rand01)() } }
}

/// Generates the exported entry point of a mod.
///
/// ```ignore
/// fn on_load(host: &goose_sdk::HostApi) { ... }
/// fn on_tick(ctx: &goose_sdk::TickCtx) { ... }
/// goose_sdk::export_mod!(name: "my-mod", on_load: on_load, on_tick: on_tick);
/// ```
/// Panics inside the callbacks are caught so they can never unwind into the host.
#[macro_export]
macro_rules! export_mod {
    (name: $name:literal, on_load: $load:path, on_tick: $tick:path $(,)?) => {
        const _: () = {
            extern "C" fn __goose_load(host: *const $crate::HostApi) {
                $crate::__set_host(host);
                let _ = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| unsafe {
                    $load(&*host)
                }));
            }
            extern "C" fn __goose_tick(ctx: *const $crate::TickCtx) {
                let _ = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| unsafe {
                    $tick(&*ctx)
                }));
            }
            static __GOOSE_VT: $crate::ModVTable = $crate::ModVTable {
                api_version: $crate::API_VERSION,
                lang: $crate::lang::RUST,
                name: concat!($name, "\0").as_ptr() as *const ::std::ffi::c_char,
                on_load: Some(__goose_load),
                on_tick: Some(__goose_tick),
                on_unload: None,
            };
            #[no_mangle]
            pub extern "C" fn goose_mod_entry() -> *const $crate::ModVTable {
                &__GOOSE_VT
            }
        };
    };
}

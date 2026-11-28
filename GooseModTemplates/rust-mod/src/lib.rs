//! Goose mod template (Rust).
//!
//! Build:  build.bat           ->  target\release\my_mod.dll
//! Install: copy the dll into the `mods\` folder next to goose.exe (see README).
//!
//! The language (Rust) is declared automatically by `export_mod!`.

use goose_sdk::*;
use std::sync::Mutex;

/// Mod state lives in a static (the host calls plain functions, not methods).
struct State {
    next_honk: f32,
}
static STATE: Mutex<State> = Mutex::new(State { next_honk: 10.0 });

/// Called once when the dll is loaded.
fn on_load(_host: &HostApi) {
    log(0, "my-mod loaded"); // 0 = info, 1 = warn, 2 = error -> goose.log
}

/// Called every rendered frame.
fn on_tick(ctx: &TickCtx) {
    let g = &ctx.goose;

    // ---- DRAW: goes on top of the goose. Colours are 0xAARRGGBB. ----
    // A little yellow dot floating above the goose's head.
    let above_head = g.neck_head + Vec2::new(0.0, -16.0);
    ctx.draw(DrawCmd::ellipse(above_head, Vec2::new(4.0, 4.0), 0xFFFFD700));

    // ---- EVENTS: sounds, cursor, ... ----
    let mut s = STATE.lock().unwrap();
    if ctx.time >= s.next_honk {
        s.next_honk = ctx.time + 10.0 + rand01() * 10.0;
        ctx.event(Event::sound(snd::HONK));
    }

    // ---- COMMANDS: talk to the goose AI ----
    // ctx.command(Command { kind: cmd::SET_SPEED_MUL, id: 0, value: 2.0 }); // 2x speed
    // ctx.command(Command { kind: cmd::FORCE_TASK, id: task::NAB_MOUSE, value: 0.0 });

    // ---- READ-ONLY INFO ----
    // g.pos, g.head (beak base), g.neck_head, g.vel, g.direction (degrees),
    // g.task (task::*), ctx.input.cursor / lmb_down / screen_w / screen_h, ctx.dt, ctx.time
    let _ = (g.task, ctx.input.cursor);
}

// name: shown in goose.log. Must be a string literal.
export_mod!(name: "my-mod", on_load: on_load, on_tick: on_tick);

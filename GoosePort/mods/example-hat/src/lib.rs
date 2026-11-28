//! Example Rust mod: puts a top hat on the goose, and every ~12 s
//! the goose gets the zoomies (3x speed for 3 s).

use goose_sdk::*;
use std::sync::Mutex;

struct State { next_zoom: f32, zoom_until: f32 }
static STATE: Mutex<State> = Mutex::new(State { next_zoom: 12.0, zoom_until: 0.0 });

fn on_load(_host: &HostApi) {
    log(0, "example-hat (Rust) loaded");
}

fn on_tick(ctx: &TickCtx) {
    let mut s = STATE.lock().unwrap();
    // top of the head = back of the head, lifted by the head radius
    let h = ctx.goose.neck_head + Vec2::new(0.0, -7.0);
    let black = 0xFF202020;
    // brim + crown + band
    ctx.draw(DrawCmd::ellipse(h, Vec2::new(10.0, 2.5), black));
    ctx.draw(DrawCmd::rect(h + Vec2::new(-6.0, -15.0), Vec2::new(12.0, 14.0), black));
    ctx.draw(DrawCmd::rect(h + Vec2::new(-6.0, -5.0), Vec2::new(12.0, 3.0), 0xFFB22222));

    if ctx.time >= s.next_zoom {
        s.zoom_until = ctx.time + 3.0;
        s.next_zoom = ctx.time + 12.0 + rand01() * 8.0;
        ctx.command(Command { kind: cmd::SET_SPEED_MUL, id: 0, value: 3.0 });
        ctx.event(Event::sound(snd::HONK));
    } else if s.zoom_until > 0.0 && ctx.time >= s.zoom_until {
        s.zoom_until = 0.0;
        ctx.command(Command { kind: cmd::SET_SPEED_MUL, id: 0, value: 1.0 });
    }
}

export_mod!(name: "example-hat", on_load: on_load, on_tick: on_tick);

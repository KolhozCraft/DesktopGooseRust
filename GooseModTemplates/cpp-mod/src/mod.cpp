// Goose mod template (C++).
//
// Build: open MyMod.slnx in Visual Studio (or use CMake), Release | x64.
// Install: copy my-mod.dll into the `mods\` folder next to goose.exe (see README).
//
// The language (C++) is declared automatically by GOOSE_EXPORT_MOD.
#include <cmath>
#include "goose_mod.h"

namespace {
float g_nextHonk = 10.f;  // mod state: plain globals
}

// Called once when the dll is loaded.
static void on_load(const GooseHostApi*) {
    goose::log(0, "my-mod loaded");   // 0 = info, 1 = warn, 2 = error -> goose.log
}

// Called every rendered frame.
static void on_tick(const GooseTickCtx* c) {
    const GooseView& g = c->goose;

    // ---- DRAW: goes on top of the goose. Colours are 0xAARRGGBB. ----
    // A little yellow dot floating above the goose's head.
    GooseVec2 aboveHead{ g.neck_head.x, g.neck_head.y - 16.f };
    goose::draw(c, goose::ellipse(aboveHead, {4.f, 4.f}, 0xFFFFD700));
    // goose::line(a, b, width, argb)   goose::rect(topLeft, size, argb)

    // ---- EVENTS: sounds, cursor, ... ----
    if (c->time >= g_nextHonk) {
        g_nextHonk = c->time + 10.f + goose::rand01() * 10.f;
        goose::event(c, GooseEvent{GOOSE_EV_SOUND, GOOSE_SND_HONK, {0, 0}, {0, 0}});
    }

    // ---- COMMANDS: talk to the goose AI ----
    // goose::command(c, GooseCommand{GOOSE_CMD_SET_SPEED_MUL, 0, 2.f});          // 2x speed
    // goose::command(c, GooseCommand{GOOSE_CMD_FORCE_TASK, GOOSE_TASK_NAB_MOUSE, 0.f});

    // ---- READ-ONLY INFO ----
    // g.pos, g.head (beak base), g.neck_head, g.vel, g.direction (degrees), g.task,
    // c->input.cursor / lmb_down / screen_w / screen_h, c->dt, c->time
    (void)g.direction;
}

// First argument: mod name shown in goose.log (string literal).
GOOSE_EXPORT_MOD("my-mod", on_load, on_tick)

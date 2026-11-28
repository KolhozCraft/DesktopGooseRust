// Example C++ mod: a red bow tie at the base of the goose's neck.
#include <cmath>
#include "../../sdk-cpp/goose_mod.h"

static void on_load(const GooseHostApi*) { goose::log(0, "example-bowtie (C++) loaded"); }

static void on_tick(const GooseTickCtx* c) {
    const GooseView& g = c->goose;
    const float r = g.direction * 0.0174532924f;
    // neck base = body center + dir * 15, body center = pos + (0,-14)
    GooseVec2 n{ g.pos.x + std::cos(r) * 15.f, g.pos.y - 14.f + std::sin(r) * 15.f - 1.f };
    const uint32_t red = 0xFFC8102E;
    goose::draw(c, goose::ellipse({n.x - 5.f, n.y}, {5.f, 3.f}, red));
    goose::draw(c, goose::ellipse({n.x + 5.f, n.y}, {5.f, 3.f}, red));
    goose::draw(c, goose::ellipse(n, {2.f, 2.f}, 0xFF8B0000));
}

GOOSE_EXPORT_MOD("example-bowtie", on_load, on_tick)

// Example C++ mod (SDK v3): a bow tie on the neck.
//  - anchored on the neck itself (a bit above its base), so it follows the neck when the goose runs
//  - two triangles + a knot, drawn differently for each of the 8 headings
//    (the engine never rotates anything for you)
//  - turns bright red while the goose is angry
#include "../../sdk-cpp/goose_mod.h"

using goose::Color;

class BowTie : public goose::Mod {
public:
    void load() override { goose::log(0, "example-bowtie (C++, SDK v3) loaded"); }

    void frame(goose::Frame& f) override {
        const GooseView& g = f.goose();
        const int d = g.state.dir8;
        if (d == GOOSE_DIR_N || d == GOOSE_DIR_NE || d == GOOSE_DIR_NW) return;   // seen from behind: no tie

        // knot position: 30% of the way up the neck
        const GooseSkeleton& b = g.bones;
        const float kx = b.neck_base.x + (b.head_back.x - b.neck_base.x) * 0.3f;
        const float ky = b.neck_base.y + (b.head_back.y - b.neck_base.y) * 0.3f;

        // wing lengths (toward the heading / away from it) per view
        const float s = (d == GOOSE_DIR_E || d == GOOSE_DIR_SE) ? 1.f : -1.f;   // heading side
        float front = 7.f, back = 7.f;                                          // S: facing us, symmetric
        if (d == GOOSE_DIR_E || d == GOOSE_DIR_W) { front = 2.f; back = 5.f; }    // side view: foreshortened
        else if (d == GOOSE_DIR_SE || d == GOOSE_DIR_SW) { front = 4.f; back = 7.f; } // three-quarter view

        const bool angry = (g.state.flags & GOOSE_STATE_ANGRY) != 0;
        const Color red = angry ? Color::rgb(255, 40, 40) : Color::rgb(200, 16, 46);
        const Color dark = Color::rgb(120, 0, 20);
        const float h = 4.f;   // wing half-height

        auto p = f.layer(GOOSE_LAYER_NECK + 1);
        // far wing (behind the heading) and near wing, each a triangle fanning out from the knot
        p.triangle({kx - s, ky}, {kx - s * (1.f + back), ky - h}, {kx - s * (1.f + back), ky + h}, red)
         .triangle({kx + s, ky}, {kx + s * (1.f + front), ky - h + (front < 4.f ? 1.f : 0.f)},
                   {kx + s * (1.f + front), ky + h - (front < 4.f ? 1.f : 0.f)}, red)
         .rect({kx - 2.f, ky - 2.f}, {4.f, 4.f}, dark);                          // knot
    }
};

GOOSE_EXPORT_MOD("example-bowtie", BowTie)

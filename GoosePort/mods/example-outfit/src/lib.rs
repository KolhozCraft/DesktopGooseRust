//! Example Rust mod (SDK v3): a little outfit for the goose.
//!  - a translucent cape BEHIND the torso            (layer below BODY_OUTLINE, alpha 150)
//!  - a jacket strictly BETWEEN torso and neck       (layer above BODY, below NECK)
//!  - a top hat whose band turns red while the goose steals the cursor (state flags)
//!  - googly eyes: native eyes hidden and replaced; pupils follow the cursor

use goose_sdk::*;

struct Outfit {
    steps: u32,
}

impl GooseMod for Outfit {
    fn load(host: &Host) -> Self {
        host.log(0, "example-outfit (Rust, SDK v3) loaded");
        Outfit { steps: 0 }
    }

    fn notify(&mut self, n: &Notify) {
        if n.kind == notify::FOOTSTEP {
            self.steps += 1;
        }
    }

    fn frame(&mut self, f: &Frame) {
        let g = f.goose();
        let b = &g.bones;
        let dir = g.dir;

        // --- cape: semi-transparent, drawn behind everything but the shadow ---
        f.layer(layer::below(layer::BODY_OUTLINE))
            .ellipse(b.tail + Vec2::new(0.0, 2.0), Vec2::new(15.0, 11.0), Color::rgba(180, 20, 40, 150));

        // --- jacket: over the white torso, under the neck ---
        let jacket = Color::rgb(40, 60, 120);
        f.layer(layer::above(layer::BODY))
            .line(b.body_center + dir * 8.0, b.body_center - dir * 8.0, 20.0, jacket)
            .ellipse(b.body_center + dir * 2.0, Vec2::new(1.5, 1.5), Color::rgb(230, 200, 60)); // button

        // --- top hat. The head is a ~17 px blob centred between head_back and head_mid, so its top edge
        //     (outline included) is 8 px above that centre. The brim overlaps the head by 2 px so the
        //     hat sits ON the head instead of floating over it.
        let stealing = g.state.flags & state::STEALING_CURSOR != 0;
        let band = if stealing { Color::rgb(220, 30, 30) } else { Color::rgb(60, 160, 90) };
        let head = b.head_back.lerp(b.head_mid, 0.5);
        let top = Vec2::new(head.x, head.y - 8.0);
        let black = Color::rgb(32, 32, 32);
        f.layer(layer::FRONT)
            .rounded_rect(top + Vec2::new(-11.0, -2.0), Vec2::new(22.0, 4.0), 2.0, black)   // brim
            .rect(top + Vec2::new(-7.0, -16.0), Vec2::new(14.0, 14.0), black)                // crown
            .rect(top + Vec2::new(-7.0, -6.0), Vec2::new(14.0, 3.0), band)                   // band
            .rect(top + Vec2::new(-5.0, -14.0), Vec2::new(2.0, 7.0), Color::rgb(72, 72, 72)); // gloss

        // --- googly eyes: replace the native ones ---
        f.hide(part::EYES);
        let cursor = f.input().cursor;
        for eye in [b.eye_l, b.eye_r] {
            let look = (cursor - eye).norm() * 1.6;
            f.layer(layer::EYES)
                .ellipse(eye, Vec2::new(4.0, 4.0), Color::rgb(255, 255, 255))
                .ellipse_outline(eye, Vec2::new(4.0, 4.0), 1.0, Color::rgb(0, 0, 0))
                .ellipse(eye + look, Vec2::new(1.8, 1.8), Color::rgb(0, 0, 0));
        }
    }
}

export_mod!(Outfit, name: "example-outfit");

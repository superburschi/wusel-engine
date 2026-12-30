// SPDX-License-Identifier: GPL-3.0-or-later

//! What the 10th Anniversary doesn't know: magic, slime, lightning, something that falls into the water. All of
//! it is made of one picture it has, a puff of smoke.

use wusel_model::Effect;
use wusel_model::effect::{Curve, Lit, Spread};

fn around<T>(middle: T, off: T) -> Spread<T> {
    Spread { middle, off }
}

/// `smoke` says where in the game's picture that is.
pub fn effects(smoke: [f32; 4]) -> Vec<Effect> {
    // A cloud that comes once and is gone
    let cloud = |name: &str, colour: [f32; 4]| Effect {
        name: name.into(),
        many: 26,
        once: true,
        place: around([0.0, 0.8, 0.0], [0.7, 0.6, 0.7]),
        speed: around([0.0, 1.1, 0.0], [1.2, 0.7, 1.2]),
        size: around(2.0, 0.7),
        life: around(1.3, 0.4),
        gap: around(0.02, 0.01),
        colour: around(colour, [0.06, 0.06, 0.06, 0.1]),
        picture: smoke,
        frames: 1,
        faster: Curve::line(1.0, 0.4),
        larger: Curve::line(0.5, 1.3),
        brighter: Curve::ONE,
        denser: Curve([1.0, 0.0, 0.0, -1.0]),
        lit: Lit::Ball,
        lies: false,
    };
    // Sparks that rise and go out. (They hide what is behind them: light alone is not seen on a bright ground)
    let sparks = |name: &str, colour: [f32; 4]| Effect {
        many: 120,
        place: around([0.0, 1.4, 0.0], [2.0, 1.4, 2.0]),
        speed: around([0.0, 1.3, 0.0], [0.3, 0.7, 0.3]),
        size: around(0.95, 0.45),
        life: around(1.0, 0.4),
        gap: around(0.008, 0.005),
        colour: around(colour, [0.1, 0.1, 0.1, 0.0]),
        larger: Curve([0.2, 3.2, -3.4, 0.0]),
        lit: Lit::Flat,
        ..cloud(name, colour)
    };
    // What flies draws a trail behind it: as it goes along, those that are there already stay
    let trail = |of: Effect| Effect {
        once: false,
        many: 24,
        place: around([0.0; 3], [0.1; 3]),
        speed: around([0.0; 3], [0.25; 3]),
        life: around(0.4, 0.1),
        gap: around(0.02, 0.005),
        ..of
    };
    vec![
        // Drops go up and fall back
        Effect {
            many: 60,
            place: around([0.0, 0.2, 0.0], [0.3, 0.1, 0.3]),
            speed: around([0.0, 4.2, 0.0], [1.4, 1.4, 1.4]),
            size: around(0.9, 0.4),
            life: around(0.9, 0.2),
            gap: around(0.004, 0.002),
            faster: Curve::line(1.0, -0.1),
            larger: Curve::line(0.6, 1.2),
            ..cloud("splash", [0.85, 0.93, 1.0, 0.75])
        },
        Effect {
            many: 50,
            place: around([0.0, 1.0, 0.0], [0.6, 0.6, 0.6]),
            speed: around([0.0, 2.0, 0.0], [3.6, 2.0, 3.6]),
            size: around(2.4, 0.9),
            life: around(1.1, 0.4),
            gap: around(0.004, 0.002),
            denser: Curve::eased(1.0, 0.0),
            // from fire to smoke
            brighter: Curve([2.9, -3.3, 0.55, 0.0]),
            ..cloud("burst", [1.0, 0.42, 0.08, 1.0])
        },
        // A column of light from the sky
        Effect {
            many: 90,
            place: around([0.0, 7.0, 0.0], [0.5, 7.0, 0.5]),
            speed: around([0.0; 3], [0.5, 0.0, 0.5]),
            size: around(2.4, 0.9),
            life: around(0.7, 0.25),
            gap: around(0.004, 0.002),
            larger: Curve::line(1.0, 0.3),
            ..sparks("lightning", [0.85, 0.93, 1.0, 1.0])
        },
        trail(Effect { size: around(0.8, 0.2), ..cloud("bolt", [0.42, 0.12, 0.6, 0.85]) }),
        trail(Effect { size: around(0.7, 0.2), ..cloud("slime", [0.45, 0.72, 0.12, 0.95]) }),
        Effect { speed: around([0.0, 0.5, 0.0], [1.3, 0.4, 1.3]), ..cloud("slimy", [0.45, 0.72, 0.12, 0.9]) },
        trail(Effect { size: around(0.6, 0.2), ..cloud("spores", [0.36, 0.85, 0.25, 0.7]) }),
        // White: whoever shows them gives them a colour
        Effect {
            many: 260,
            size: around(0.42, 0.24),
            gap: around(0.0035, 0.0025),
            // (they flash, then have their colour)
            brighter: Curve([2.6, -4.4, 3.2, 0.0]),
            ..sparks("glitter", [0.95, 0.95, 0.95, 1.0])
        },
        cloud("mist", [0.94, 0.94, 0.94, 0.85]),
    ]
}

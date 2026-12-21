use super::{props::Prop::*, scene::*};
use std::f32::consts::TAU;

pub fn draw(s: &mut Scene, i: usize) {
    let (t, x, y, k) = (s.t, s.x, s.y, s.scale);
    match i {
        5 => {
            let dig = phase(t, 0., 0.27);
            let dive = ease(phase(t, 0.25, 0.38));
            let rise = ease(phase(t, 0.45, 0.57));
            let fall = phase(t, 0.71, 0.91);
            if t < 0.44 {
                s.layer(Hole, x, y - 5. * k, 66. * dig, 16. * dig, 0., 1. - phase(t, 0.36, 0.44), false);
                s.body.frame = (t * 64.) as u32 % 4;
                s.body.angle = -0.28 + 0.19 * beat(t, 14.) - dive;
                s.body.height *= 1. - dive;
                s.body.width *= 1. - dive * dive;
                s.alpha = 1. - phase(t, 0.33, 0.38);
                if t < 0.3 {
                    s.burst(Dirt, x - 9. * k, y, (t * 14.).fract(), 44.);
                }
            } else if t < 0.45 {
                s.alpha = 0.;
            } else {
                let apex = (s.view.ceiling - 56. * k).max(y);
                let (cx, cy) = s.view.position((x, y));
                let px = mix((cx + 125. * k).min(s.view.size[0] - 30. * k), cx, ease(fall));
                let py = mix(apex, cy, fall * fall);
                (s.body.x, s.body.y) = s.view.local((px, py));
                // Slide a full-size, upside-down face past the top clip plane.
                // Keep its proportions while the ears and snout appear.
                s.body.angle = std::f32::consts::PI * (1.-ease(phase(t,0.58,0.71)));
                s.body.y += (1. - rise) * 52. * k;
                s.body.flip_x = t < 0.57 || (0.63..0.69).contains(&t);
                s.body.frame = if t < 0.71 {
                    6
                } else if t < 0.91 {
                    5
                } else {
                    1
                };
                if fall == 1. {
                    let land = phase(t, 0.91, 1.);
                    s.body.height *= 1. - arc(land) * 0.3;
                    s.burst(Dirt, x, y, land, 31.);
                }
            }
        }
        6 => {
            let (a, b) = s.particle.unwrap_or((x + 64. * k, y + 118. * k));
            let catch = phase(t, 0., 0.59);
            let at = (x + (a - x) * 0.55).clamp(s.left, s.right);
            s.body.x = mix(x, at, ease(phase(t, 0.31, 0.59)));
            s.body.flip_x = a < x;
            s.body.height *= 1. - arc(phase(t, 0., 0.32)) * 0.28;
            s.jump(phase(t, 0.32, 0.86), 45.);
            let (lx, ly) = if catch < 1. {
                (mix(a, at, catch) + beat(catch, 2.) * 8. * k, mix(b, y + 78. * k, catch))
            } else {
                (at, s.body.y + 33. * k)
            };
            s.layer(Leaf, lx, ly, 19., 16., beat(catch, 2.) * 0.8, 1., true);
        }
        7 => {
            let edge = s.edge();
            let d = if edge < x { -1. } else { 1. };
            s.run(mix(x, edge, ease(phase(t, 0., 0.39))));
            s.body.angle = -d * arc(phase(t, 0.4, 0.6)) * 0.45;
            let get = phase(t, 0.56, 0.8);
            s.prop(Cap, mix(edge + d * 24. * k, edge - d * 22. * k, get), y + k * (arc(get) * 56. + 12. * get), 21., 23.);
            s.prop(Basket, s.body.x - d * 23. * k, y, 26., 24.);
            if t > 0.8 {
                s.jump(phase(t, 0.8, 1.), 13.);
            }
        }
        8 => {
            let p = phase(t, 0., 0.68);
            s.body.x += k * beat(p, 4.) * 12.;
            s.body.flip_x = beat(p, 4.) < 0.;
            s.body.angle = beat(p, 4.) * 0.38;
            s.layer(Tail, s.body.x + 22. * k * (TAU * p * 4.).cos(), y + 10. * k, 38., 30., p * TAU * 4., 1., true);
            if p == 1. {
                s.body.frame = 6;
                for n in 0..3 {
                    s.prop(Spark, x + 22. * k * beat(t * 2. + n as f32 / 3., 1.), y + (51. + n as f32 * 3.) * k, 11., 12.);
                }
            }
        }
        9 => {
            let aim = s.target.0.clamp(s.left, s.right);
            let p = phase(t, 0.6, 0.82);
            let recoil = phase(t, 0.82, 1.);
            s.run(mix(x, aim, 0.7 * ease(phase(t, 0.08, 0.6)) + 0.3 * p - 0.21 * recoil));
            s.body.height *= 0.75 + 0.25 * p;
            if t >= 0.6 {
                s.jump(p, 31.);
                s.body.y += arc(recoil) * 18. * k;
            }
            if t > 0.8 {
                s.burst(Spark, aim, y, phase(t, 0.8, 1.), 25.);
            }
        }
        10 => {
            s.body.frame = 6;
            let sneeze = arc(phase(t, 0.83, 0.95));
            s.body.height *= 0.69 + 0.04 * beat(t, 3.) + sneeze * 0.25;
            s.body.angle = sneeze * 0.42;
            s.prop(Tail, x - 6. * k, y, 52., 24.);
            if t < 0.83 {
                let size = 12. + beat(t, 3.) * 6.;
                s.prop(Bubble, x + 18. * k, y + 21. * k, size, size);
            }
            let leaf = phase(t, 0.48, 0.83);
            s.layer(
                Leaf,
                x + (15. + 13. * beat(leaf, 2.)) * k,
                y + (23. + (1. - leaf) * 85.) * k,
                15.,
                13.,
                leaf * TAU,
                leaf * (1. - sneeze),
                true,
            );
            if t > 0.83 {
                s.burst(Leaf, x + 17. * k, y + 22. * k, phase(t, 0.83, 1.), 42.);
            }
        }
        _ => {}
    }
}

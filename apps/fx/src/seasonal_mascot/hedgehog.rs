use super::{props::Prop::*, scene::*};
use std::f32::consts::TAU;
pub const ATLAS: &[u8; 40 * 44 * 4 * 8] = include_bytes!("../hedgehog_atlas.bin");
pub fn draw(s: &mut Scene, i: usize) {
    let (t, x, y, k) = (s.t, s.x, s.y, s.scale);
    let (p, q) = (arc(t), ease(t));
    let dir = if x > s.far() { -1. } else { 1. };
    let end = s.far();
    match i {
        0 => {
            let v = phase(t, 0., 0.6);
            s.prop(Apple, x - 10. * k, mix(s.view.ceiling, y + 36. * k, v * v) + arc(phase(t, 0.6, 0.8)) * 16. * k, 22., 22.);
            s.body.angle = -arc(phase(t, 0.52, 0.75)) * 0.3;
        }
        1 => {
            let v = 1. - (t * 3. % 2. - 1.).abs();
            s.body.x = mix(x, end, v);
            s.body.angle = v * TAU * 3.;
            s.jump((t * 3.).fract(), 22.);
            s.prop(Quills, s.body.x, s.body.y, 47. * p, 48. * p);
        }
        2 | 10 => {
            if i == 2 {
                s.jump(phase(t, 0., 0.45), 49.);
            } else {
                s.body.frame = 6;
                s.body.height *= 1. - 0.3 * p;
                s.prop(Zzz, x + 20. * k, y + 40. * k, 24., 23.);
            }
            for j in 0..7 {
                s.layer(Leaf, x + (j as f32 - 3.) * 10. * k, y - 4. * k, 33., 16. + (j % 3) as f32 * 6., j as f32, 1., true)
            }
            if i == 2 && t > 0.4 {
                s.burst(Leaf, x, y, phase(t, 0.4, 0.78), 72.);
                s.prop(Leaf, x - 7. * k, s.body.y + 35. * k, 18., 13.);
            }
        }
        3 => {
            let v = phase(t, 0.36, 0.6);
            s.run(mix(x, end, phase(t, 0.6, 1.)));
            s.body.angle = -0.3 * arc(phase(t, 0., 0.4));
            s.prop(Cap, s.body.x + (25. - 35. * v) * k, y + (38. * v + 25. * arc(v)) * k, 25., 25.);
        }
        4 => {
            s.layer(Pad, x, y + 35. * k, 74., 24., 0.2 * beat(t, 3.), 1., true);
            s.prop(Drop, x + 35. * k, y + 45. * k * (1. - (t * 5.).fract()), 10., 13.);
        }
        5 => {
            let v = arc(phase(t, 0.3, 0.6));
            s.layer(Quills, x, y - 10. * k, 68. * v, 70. * v, 0., 1., false);
            s.body.angle = -0.35 * v;
            s.burst(Spark, x + 19. * k, y + 20. * k, phase(t, 0.48, 0.9), 41.);
        }
        6 => {
            let a = beat(t, 1.);
            s.body.flip_x = a < 0.;
            s.body.angle = a * 0.17;
            s.prop(Spark, x + a * 55. * k, y + k * (61. + beat(t, 3.) * 17.), 13., 13.);
        }
        7 => {
            let v = arc((t * 3.).fract());
            s.body.angle = -0.25 * (1. - v);
            s.prop(Nut, mix(x + dir * 22. * k, s.target.0.clamp(s.left, s.right), v), y + arc(v) * 28. * k, 23., 22.);
        }
        8 => {
            s.run(mix(x, s.edge(), q));
            s.prop(Apple, s.body.x, y + 35. * k * (1. - q), 21., 21.);
        }
        9 => {
            s.layer(Shade, x + 40. * k * (1. - q), y, 120. * p, 70. * p, 0., p, false);
            s.body.height *= 1. - 0.34 * p;
            s.body.angle = TAU * p;
            s.prop(Quills, x, y, 48. * p, 49. * p);
        }
        _ => unreachable!(),
    }
}

use super::{props::Prop::*, scene::*};
use std::f32::consts::TAU;
pub const ATLAS: &[u8; 40 * 44 * 4 * 8] = include_bytes!("../bee_atlas.bin");
pub fn draw(s: &mut Scene, i: usize) {
    let (t, x, y, k) = (s.t, s.x, s.y, s.scale);
    let (p, q) = (arc(t), ease(t));
    let dir = if x > s.far() { -1. } else { 1. };
    let end = s.far();
    match i {
        0 | 5 => {
            let a = x + dir * 68. * k;
            let f = if i == 5 { 0.12 * beat(t, 3.) } else { 0. };
            s.layer(Daisy, a, y + 30. * k, 44., 44., f, 1., false);
            s.body.x = mix(x, a, p);
            s.body.y += k * p * (58. + beat(t, 3.) * 5.);
            if i == 0 {
                s.burst(Spark, a, y + 48. * k, phase(t, 0.28, 0.83), 48.);
            } else {
                s.body.angle = f;
                s.body.frame = 6;
            }
        }
        1 => {
            s.body.x = mix(x, s.target.0 + beat(t, 2.) * 72. * k, p);
            s.body.y = mix(y, s.target.1 + beat(t, 4.) * 31. * k, p);
        }
        2 => {
            let a = s.view.size[0] * 0.72;
            s.layer(Glass, a, y + 32. * k, 12., 96., 0., p, false);
            s.body.x = mix(x, a - 19. * k, 1. - (2. * t - 1.).abs());
            s.body.y += k * p * 62.;
            if t > 0.5 {
                s.body.angle = TAU * phase(t, 0.5, 1.);
                s.burst(Spark, a, s.body.y, phase(t, 0.5, 0.86), 34.);
            }
        }
        3 => {
            let a = if dir > 0. { s.view.size[0] - 27. } else { 27. };
            s.prop(Hive, a, y + 23. * k, 45., 50.);
            s.body.x = mix(x, a, p);
            s.body.y += k * p * (65. + beat(t, 4.) * 12.);
            if t < 0.5 {
                s.prop(Basket, s.body.x, s.body.y - 13. * k, 24., 22.);
            }
        }
        4 => {
            s.body.x = mix(x, end, ease(phase(t, 0., 0.24)));
            s.body.y += arc(phase(t, 0., 0.43)) * k * 121.;
            s.burst(Spark, x, y, phase(t, 0., 0.34), 39.);
        }
        6 => {
            let a = mix(x, end, q);
            s.body.x = a + beat(t, 3.) * 48. * k;
            s.body.y += p * 71. * k;
            s.prop(Fly, a + beat(t + 0.07, 3.) * 61. * k, y + (84. + beat(t, 4.) * 24.) * k, 24., 28.);
        }
        7 => {
            s.prop(Pad, x, y + 34. * k, 74., 24.);
            for n in 0..5 {
                s.prop(Drop, x + (n as f32 - 2.) * 13. * k, y + (48. + 50. * (1. - (t * 7. + n as f32 * 0.33).fract())) * k, 7., 12.);
            }
        }
        8 => {
            s.body.x = mix(x, end, q);
            s.body.y += k * (65. + beat(t, 4.) * 25.) * p;
            s.prop(Daisy, end, y, 40., 43.);
            for j in 1..5 {
                s.layer(Arrow, s.body.x - dir * (j * 23) as f32 * k, s.body.y, 18., 14., if dir < 0. { TAU * 0.5 } else { 0. }, p, false);
            }
        }
        9 => {
            s.body.angle = beat(t, 7.) * 0.14;
            s.prop(Paw, x + 15. * k, y + (14. + beat(t, 6.) * 7.) * k, 11., 12.);
        }
        10 => {
            s.body.x = mix(x, end, phase(t, 0.44, 0.56)) + k * p * beat(t, 6.) * 80.;
            s.body.y = mix(y, s.view.size[1], p);
            s.alpha = 1. - arc(phase(t, 0.4, 0.6));
        }
        _ => unreachable!(),
    }
}

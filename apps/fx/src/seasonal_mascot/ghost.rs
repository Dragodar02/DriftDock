use super::{props::Prop::*, scene::*};
use std::f32::consts::TAU;
pub const ATLAS: &[u8; 40 * 44 * 4 * 8] = include_bytes!("../ghost_atlas.bin");
pub fn draw(s: &mut Scene, i: usize) {
    let (t, x, y, k) = (s.t, s.x, s.y, s.scale);
    let (p, q) = (arc(t), ease(t));
    let dir = if x > s.far() { -1. } else { 1. };
    let end = s.far();
    match i {
        0 => {
            let side = (s.target.0.abs() as usize) % 4;
            let d = 22. * k * p;
            let [w, h] = s.view.size;
            let pos = match side {
                0 => (d, h * 0.52),
                1 => (w - d, h * 0.52),
                2 => (w * 0.4, h - 55. * k),
                _ => (w * 0.6, d),
            };
            (s.body.x, s.body.y) = s.view.local(pos);
            s.alpha = p;
            s.body.angle = beat(t, 2.) * 0.25;
        }
        1 | 7 => {
            let w = s.view.size[0];
            for j in 0..6 {
                let v = (t - 0.018 * j as f32).max(0.);
                let pos = s.view.local((w * v, s.view.size[1] * (0.5 + beat(v, 2.) * 0.14)));
                if j == 0 {
                    (s.body.x, s.body.y) = pos;
                } else if i == 1 {
                    s.layer(Bubble, pos.0, pos.1, 33. - 4. * j as f32, 32., 0., 0.48, false);
                } else if j == 4 {
                    s.prop(Bat, pos.0, pos.1, 37., 39.);
                }
            }
        }
        2 => {
            let v = phase(t, 0.28, 0.37) - phase(t, 0.51, 0.72);
            s.body.width *= 1. + v;
            s.body.height *= 1. + v;
            s.body.angle = beat(t, 9.) * 0.19;
            s.body.frame = 7;
        }
        3 => {
            s.alpha = 1. - (phase(t, 0.1, 0.3) - phase(t, 0.76, 0.94));
            s.body.x = mix(x, end, q);
            s.layer(Eyes, s.body.x, y + 23. * k, 23., 16., 0., 1. - s.alpha, true);
        }
        4 => {
            let a = x + 50. * k * beat(t, 2.);
            let b = y + k * (43. + (TAU * t * 2.).cos() * 21.);
            s.layer(Sun, a, b - 41. * k, 114., 114., 0., 1., false);
            s.layer(Lantern, a, b, 35., 37., TAU * t * 2., 1., true);
        }
        5 => {
            s.body.x = x + 54. * k * p;
            s.prop(Basket, x + 87. * k, y, 43., 42.);
            if t > 0.42 {
                s.prop(Candy, s.body.x + 18. * k, y + 23. * k, 23., 16.);
            }
        }
        6 => {
            for j in 1..8 {
                let v = phase(t, 0.05 * j as f32, 0.55);
                s.layer(Ice, x + dir * j as f32 * 12. * k, y - 4. * k, 18., 13. * v, 0., p, false);
            }
            s.burst(Snow, x + 13. * k, y + 17. * k, (t * 3.).fract(), 49.);
        }
        8 => {
            s.body.y += k * (25. + beat(t, 4.) * 15.);
            for d in [-1., 1.] {
                let mut sprite = s.body;
                sprite.x += d * k * 52. * p;
                sprite.y += d * k * beat(t, 4.) * 21.;
                s.back.push(Layer { sprite, alpha: 0.47 * p, actor: true });
            }
        }
        9 => {
            s.prop(Book, x, y, 44., 27.);
            for j in 0..4 {
                let v = (t * 2. + j as f32 / 4.).fract();
                s.layer(Page, x + k * beat(v, 1.) * 39., y + v * 95. * k, 16., 19., TAU * v, arc(v), true);
            }
        }
        10 => {
            s.body.frame = 6;
            let a = s.view.local((39. * k, s.view.size[1] - 82. * k));
            s.body.x = mix(x, a.0, p);
            s.body.y = mix(y, a.1, p);
            let v = (t * 4.).fract();
            s.prop(Bubble, s.body.x + 22. * k, s.body.y + (25. + 35. * v) * k, 24. * v, 25. * v);
        }
        _ => unreachable!(),
    }
}

use super::{props::Prop::*, scene::*};
use std::f32::consts::TAU;
pub const ATLAS: &[u8; 40 * 44 * 4 * 8] = include_bytes!("../penguin_atlas.bin");
pub fn draw(s: &mut Scene, i: usize) {
    let (t, x, y, k) = (s.t, s.x, s.y, s.scale);
    let (p, q) = (arc(t), ease(t));
    let dir = if x > s.far() { -1. } else { 1. };
    let end = s.far();
    match i {
        0 => {
            s.run(mix(x, end, t * t));
            s.body.angle = -dir * p * 1.6;
            s.body.y -= p * 10. * k;
            s.layer(Ice, mix(x, end, t * t * 0.5), y, (end - x).abs() * t * t / k, 6., 0., p, false);
        }
        1 => {
            let a = x + 28. * k;
            s.layer(Hole, a, y - 3. * k, 34., 12., 0., p, false);
            s.body.angle = -arc(phase(t, 0., 0.4)) * 0.55;
            if t > 0.38 {
                let h = phase(t, 0.38, 0.79);
                s.layer(Fish, a - 24. * k * h, y + arc(h) * 52. * k, 24., 17., h * TAU, 1., true);
                if h == 1. {
                    s.jump(phase(t, 0.79, 1.), 22.)
                }
            }
        }
        2 => {
            let v = phase(t, 0.25, 0.75);
            let a = if s.target.0 < x { s.left } else { s.right };
            let aim = s.target.0.clamp(s.left, s.right);
            let h = (s.target.1 - y).clamp(22. * k, 144. * k);
            let u = (v * 2.).min(1.);
            let w = (v * 2. - 1.).max(0.);
            let px = mix(mix(x, aim, u), a, w);
            let py = y + mix(18. * k, h, arc(v));
            if v < 1. {
                s.prop(Snow, px, py, 16., 17.);
            } else {
                s.burst(Snow, a, py, phase(t, 0.75, 1.), 55.);
            }
        }
        3 => {
            s.run(mix(x, end, q));
            s.layer(Scarf, s.body.x - dir * k * 29., y + 17. * k, 44., 15., beat(t, 8.) * 0.34, 1., false);
        }
        4 => {
            let v = phase(t, 0.25, 0.84);
            s.body.y = mix(s.view.ceiling - 60. * k, y, v * v);
            s.body.angle = TAU * v;
            s.alpha = phase(t, 0., 0.2);
            if v == 1. {
                s.burst(Snow, x, y, phase(t, 0.84, 1.), 72.)
            }
        }
        5 => {
            s.body.x += k * beat(t, 3.) * 25.;
            s.jump((t * 8.).fract(), 16.);
            s.body.angle = beat(t, 6.) * 0.3;
            s.prop(Note, x + 25. * k, y + (50. + beat(t, 4.) * 12.) * k, 18., 20.);
        }
        6 => {
            for n in 0..6 {
                let v = phase(t, n as f32 * 0.1, 0.12 + n as f32 * 0.1);
                s.prop(Ice, x + (25. + (n % 3) as f32 * 16.) * k, y + (n / 3) as f32 * 10. * k, 18. * v, 15. * (1. - phase(t, 0.74, 1.)));
            }
            s.body.angle = beat(t, 6.) * 0.21;
        }
        7 => {
            s.body.x += k * 45. * ease(phase(t, 0.42, 0.74));
            s.prop(Snow, x, y - 6. * k, 95. * p, 75. * p);
            if t > 0.73 {
                s.burst(Snow, s.body.x, y, phase(t, 0.73, 1.), 52.)
            }
        }
        8 => {
            s.body.x += beat(t, 25.) * k * 2.;
            s.body.height *= 0.86;
            let v = (t * 3.).fract();
            s.layer(Bubble, x + 20. * k * v, y + k * (15. + 21. * v), 19. * v, 18. * v, 0., arc(v), true);
        }
        9 => {
            let a = s.view.size[0] * t;
            let v = phase(t, 0.19, 0.54);
            let b = y + 125. * k;
            s.layer(Gull, a, b, 53., 33., beat(t, 5.) * 0.24, 1., true);
            s.prop(Fish, mix(x, a, v), mix(y + 22. * k, b, v) + k * 64. * arc(v), 22., 16.);
        }
        10 => {
            s.body.frame = 6;
            s.body.x = mix(x, end, q);
            s.body.y += k * p * (89. + beat(t, 3.) * 13.);
            s.prop(Ice, s.body.x, s.body.y - 10. * k, 78., 23.);
            s.prop(Zzz, s.body.x + 23. * k, s.body.y + 42. * k, 24., 26.);
        }
        _ => unreachable!(),
    }
}

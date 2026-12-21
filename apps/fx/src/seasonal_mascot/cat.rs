use super::{props::Prop::*, scene::*};
use std::f32::consts::TAU;

pub fn draw(s: &mut Scene, i: usize) {
    let (t, x, y, k) = (s.t, s.x, s.y, s.scale);
    match i {
        5 => {
            let (u, v) = s.particle.unwrap_or((x + 44. * k, y + 118. * k));
            let hop = phase(t, 0.28, 0.8);
            s.jump(hop, 38.);
            let wave = arc(phase(t, 0., 0.62));
            s.prop(Paw, x + 18. * k, s.body.y + (15. + 26. * wave) * k, 16., 17.);
            let p = phase(t, 0., 0.56);
            let q = ease(phase(t, 0.56, 0.87));
            s.layer(
                Petal,
                mix(u, x + 18. * k, p) - q * 20. * k + beat(p, 2.) * 9. * k,
                mix(v, s.body.y + 42. * k, p) + arc(q) * 15. * k,
                16.,
                15.,
                p * TAU + q,
                1.,
                true,
            );
        }
        6 => {
            let approach = phase(t, 0., 0.38);
            s.run((x + 29. * k * approach).min(s.right));
            let paw = arc(phase(t, 0.33, 0.62));
            let hit = phase(t, 0.46, 0.87);
            s.layer(
                Icon,
                x + k * (60. + 10. * arc(hit)),
                y - 24. * k + 8. * arc(hit),
                38.,
                38.,
                beat(hit, 2.) * 0.53,
                arc(t) * 0.82,
                false,
            );
            s.prop(Paw, s.body.x + k * (12. + 14. * paw), y + 11. * k, 17., 16.);
            if t > 0.72 {
                s.body.frame = 7;
                s.body.angle = 0.15;
            }
        }
        7 => {
            s.layer(Sun, x, y - 18. * k, 155., 115., 0., arc(t), false);
            s.body.height *= 1. - 0.28 * arc(t).sqrt();
            s.body.width *= 1. + 0.08 * arc(t);
            if beat(t, 3.) < -0.5 {
                s.body.frame = 6;
            }
        }
        8 => {
            let p = phase(t, 0., 0.8);
            let far = s.far();
            let path = |p: f32| mix(x, far, (1. - (p * TAU * 1.5).cos()) * 0.5);
            let aim = path(p);
            s.layer(Laser, aim, y, 12., 12., 0., 1. - phase(t, 0.8, 0.85), true);
            let chase = phase(t, 0.08, 0.86);
            s.run(path(chase));
            s.body.flip_x = aim < s.body.x;
            if t > 0.86 {
                let tumble = phase(t, 0.86, 1.);
                s.body.angle = tumble * 1.55;
                s.burst(Spark, s.body.x, y, tumble, 39.);
            }
        }
        9 => {
            let enter = phase(t, 0.13, 0.37);
            let pop = phase(t, 0.67, 0.94);
            let inside = ease(enter) - ease(pop);
            s.body.height *= 1. - inside * 0.09;
            s.body.y += (arc(enter) * 36. + arc(pop) * 67.) * k;
            s.layer(Carton, x, y - 2. * k, 62., 36., beat(t, 8.) * 0.05 * inside, (phase(t, 0., 0.14) - phase(t, 0.88, 1.)).max(0.), true);
            if t > 0.67 {
                s.burst(Heart, x, y + 32. * k, phase(t, 0.67, 1.), 62.);
            }
        }
        10 => {
            let d = if s.edge() < x { 1. } else { -1. };
            let p = ease(phase(t, 0., 0.25));
            s.run(mix(x, s.edge(), p));
            s.layer(Moon, s.edge() + d * 71. * k, y + 69. * k, 37., 39., 0., arc(t).sqrt(), false);
            if p == 1. {
                s.body.frame = if beat(t, 7.) > 0. { 7 } else { 1 };
                s.body.angle = 0.14 * beat(t, 7.);
                let q = (t * 4.).fract();
                s.layer(Note, s.edge() + k * d * (12. + 37. * q), y + k * (41. + 42. * q), 14., 16., q, arc(q), true);
                s.layer(Kitten, s.edge() + k * d * 45., y, 26., 28., 0.1 * beat(t, 7.), arc(phase(t, 0.4, 1.)), false);
            }
        }
        _ => {}
    }
}

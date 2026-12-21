use super::{props::Prop::*, scene::*};
use std::f32::consts::TAU;

pub fn draw(s: &mut Scene, i: usize) {
    let (t, x, y, k) = (s.t, s.x, s.y, s.scale);
    match i {
        5 => {
            // Each landing leaves a drying, translucent puddle. The fifth jump is a cannonball.
            let start = s.x;
            let end = s.far();
            let index = (t * 5.).floor().min(4.);
            let local = (t * 5. - index).clamp(0., 1.);
            let hop = phase(local, 0.07, 0.7);
            let splash = phase(local, 0.7, 1.);
            let big = index == 4.;
            s.run(mix(start, end, (index + ease(hop)) / 5.));
            s.jump(hop, if big { 92. } else { 42. });
            if big {
                s.body.angle = hop * TAU;
            }
            for j in 0..=index as usize {
                let px = mix(start, end, (j + 1) as f32 / 5.);
                let age = t * 5. - j as f32;
                let fade = phase(age, 0., 0.35) * (1. - phase(age, 1., 2.8)) * (1. - phase(t, 0.97, 1.));
                let w = if j == 4 { 119. } else { 55. };
                s.layer(Pool, px, y - 7. * k, w * fade, 16., 0., fade, false);
            }
            if local > 0.7 {
                let px = s.body.x;
                s.body.height *= 1. - arc(splash) * 0.32;
                s.layer(Ripple, px, y - 9. * k, 28. + splash * if big { 130. } else { 48. }, 16., 0., 1. - splash, true);
                s.burst(Drop, px, y, splash, if big { 108. } else { 57. });
                if big {
                    s.layer(Ripple, px, y - 12. * k, splash * 190., 25., 0., 1. - splash, true);
                }
            }
        }
        6 => {
            let (u, v) = s.particle.unwrap_or((x + 68. * k, y + 76. * k));
            let a = u + beat(t.min(0.52), 2.) * 12. * k;
            let b = v + beat(t.min(0.52), 3.) * 10. * k;
            let p = phase(t, 0.44, 0.52) - phase(t, 0.52, 0.72);
            let dx = a - x;
            let dy = b - y - 27. * k;
            s.body.flip_x = dx < 0.;
            if t < 0.52 {
                s.prop(if !(6..20).contains(&s.view.hour) { Spark } else { Fly }, a, b - 6. * k, 16., 15.);
            }
            if p > 0. {
                s.layer(Tongue, x + dx * p * 0.5, y + 23. * k + dy * p * 0.5, p * dx.hypot(dy) / k, 8., dy.atan2(dx), 1., true);
            }
            if t > 0.52 {
                s.burst(Spark, a, b, phase(t, 0.52, 0.86), 26.);
            }
        }
        7 => {
            s.run(mix(x, s.far(), ease(t)));
            s.jump(t, 100.);
            s.body.angle = beat(t, 3.) * 0.18;
            s.layer(Parasol, s.body.x, s.body.y + 33. * k, (60. + 12. * beat(t, 14.)) * arc(t).sqrt(), 39., s.body.angle, 1., true);
        }
        8 => {
            let pulse = beat(t, 8.) * 0.5 + 0.5;
            s.prop(Throat, x + 6. * k, y + 8. * k, 14. + pulse * 15., 11. + pulse * 13.);
            for j in 0..3 {
                let p = (t * 3. + j as f32 / 3.).fract();
                s.layer(Note, x + beat(p, 1.) * 20. * k, y + k * (43. + p * 41.), 16., 18., p, arc(p), true);
            }
        }
        9 => {
            let px = mix(x, s.far(), ease(t));
            let h = arc(t).sqrt();
            s.body.x = px;
            s.body.y += k * (10. + beat(t, 5.) * 3.) * h;
            s.layer(Pool, px, y - 7. * k, 145. * h, 18., 0., h, false);
            s.layer(Pad, px, y, 78. * h, 24., 0.11 * beat(t, 5.), 1., true);
            s.layer(Oar, px + 21. * k, y, 15., 45., beat(t, 4.) * 0.85, h, true);
        }
        10 => {
            s.layer(Rainbow, x, y + 43. * k, 123., 58., 0., arc(t).sqrt(), false);
            s.body.angle = -0.2 * arc(t) + phase(t, 0.56, 0.9) * TAU;
            if t > 0.56 {
                s.jump(phase(t, 0.56, 0.9), 32.);
            }
            if t < 0.5 {
                s.prop(Throat, x + 8. * k, y + 10. * k, 17., 14. + beat(t, 6.) * 4.);
            }
        }
        _ => {}
    }
}

use super::{props::Prop::*, scene::*};
use std::f32::consts::TAU;
pub const ATLAS: &[u8; 40 * 44 * 4 * 8] = include_bytes!("../chameleon_atlas.bin");
// Quantize nine points once at action start. Retain only the most frequent palette index.
#[cfg(not(windows))]
pub fn sample(view: View, _x: f32, _y: f32) -> u32 {
    // No screen capture. Use a time-of-day palette instead of reading other apps.
    if view.monitor == [0; 4] {
        return 0; // the offscreen reference has no attached display
    }
    match view.hour {
        6..=10 => 2,
        11..=16 => 3,
        17..=20 => 5,
        _ => 4,
    }
}

#[cfg(windows)]
pub fn sample(view: View, x: f32, y: f32) -> u32 {
    use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
    let [l, t, r, b] = view.monitor;
    if r <= l || b <= t {
        return 0;
    }
    let (a, h) = view.position((x, y));
    let px = l + (a / view.size[0] * (r - l) as f32) as i32;
    let py = b - (h / view.size[1] * (b - t) as f32) as i32;
    let mut votes = [0u8; 8];
    unsafe {
        let dc = GetDC(None);
        if dc.is_invalid() {
            return 0;
        }
        for dx in [-40, 0, 40] {
            for dy in [50, 65, 80] {
                let c = GetPixel(dc, (px + dx).clamp(l, r - 1), (py - dy).clamp(t, b - 1)).0;
                if c == u32::MAX {
                    continue;
                }
                let palette = [0x7fd250, 0xdd5861, 0xf2af39, 0x4ccdb9, 0x6389d6, 0xb779d6, 0xdedbc9, 0x645c6b];
                let idx = (0..8)
                    .min_by_key(|&i| {
                        let rgb = palette[i];
                        (0..3).map(|j| (((c >> (8 * j)) & 255u32) as i32 - ((rgb >> (16 - j * 8)) & 255i32)).pow(2)).sum::<i32>()
                    })
                    .unwrap_or(0);
                votes[idx] += 1;
            }
        }
        let _ = ReleaseDC(None, dc);
    }
    (0..8).max_by_key(|&i| votes[i]).unwrap_or(0) as u32
}
pub fn draw(s: &mut Scene, i: usize) {
    let (t, x, y, k) = (s.t, s.x, s.y, s.scale);
    let (p, q) = (arc(t), ease(t));
    let dir = if x > s.far() { -1. } else { 1. };
    let end = s.far();
    match i {
        0 => {
            s.body.frame = if t < 0.18 || t > 0.9 { 0 } else { s.tint };
            s.body.angle = beat(t, 2.) * 0.1;
        }
        1 => {
            let v = phase(t, 0.31, 0.48) - phase(t, 0.48, 0.69);
            s.prop(Butterfly, x + k * (18. + 59. * (1. - phase(t, 0.48, 0.69))), y + (20. + beat(t.min(0.48), 2.) * 13.) * k, 24., 21.);
            s.prop(Tongue, x + (15. + 30. * v) * k, y + 21. * k, 66. * v, 7.);
        }
        2 => {
            s.body.x = mix(x, end, q);
            s.body.flip_x = dir < 0.;
        }
        3 => {
            s.prop(Specs, x + 10. * k, y + (21. + 40. * (1. - phase(t, 0., 0.35))) * k, 34., 21.);
            s.body.angle = beat(t, 2.) * 0.1;
            if t > 0.4 {
                s.burst(Spark, x, y + 34. * k, phase(t, 0.4, 0.9), 42.);
            }
        }
        4 => {
            s.body.x = mix(x, s.view.window_edge, p);
            s.body.angle = p * TAU * 0.25;
            s.body.y = mix(y, s.view.ceiling * 0.8, p);
        }
        5 => {
            s.alpha = 1. - 0.95 * (phase(t, 0., 0.35) - phase(t, 0.8, 0.88));
            if t > 0.8 {
                s.burst(Spark, x, y, phase(t, 0.8, 1.), 45.)
            }
        }
        6 => {
            s.prop(Cone, x + 21. * k, y + 83. * k, 28., 36.);
            let v = phase(t, 0.2, 0.7);
            s.prop(Drop, x + 17. * k, y + k * (85. - 54. * v * v), 11., 12.);
            s.jump(phase(t, 0.6, 0.91), 12.);
        }
        7 => {
            s.layer(Mat, x, y - 6. * k, 106., 23., 0., 1., false);
            s.jump((t * 6.).fract(), 18.);
            s.body.angle = beat(t, 5.) * 0.37;
        }
        8 => {
            s.body.x = mix(x, end, q);
            s.body.y += k * (38. + beat(t, 3.) * 21.) * p;
            s.layer(Pool, s.body.x, s.body.y - 34. * k, 155., 49., beat(t, 3.) * 0.2, p, false);
            s.prop(Pad, s.body.x, s.body.y - 6. * k, 79., 17.);
            s.burst(Drop, s.body.x, s.body.y, (t * 4.).fract(), 60.);
        }
        9 => {
            s.body.angle = beat(t, 3.) * 0.15;
            let v = phase(t, 0.32, 0.8);
            s.layer(Rainbow, x + 49. * k * v, y + 16. * k, 105. * v, 43., -0.25, arc(v), true);
            s.burst(Spark, x + 18. * k, y + 20. * k, v, 69.);
        }
        10 => {
            s.body.frame = 6;
            s.body.y += k * 42. * p;
            s.layer(Sun, x, y - 19. * k, 115., 112., 0., p, false);
            s.prop(Lamp, x, y, 46. * p, 49. * p);
            s.prop(Zzz, x + 29. * k, s.body.y + 35. * k, 24., 25.);
        }
        _ => unreachable!(),
    }
}

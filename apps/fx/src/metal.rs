//! Point-space scene adapter. AppKit supplies local geometry, Metal consumes batches of quads.
//! On Windows only the tests compile this adapter. The live renderer remains D3D11.
use crate::{
    santa::{self, DockZone, MascotTuning, Santa, SantaInput, SpriteDraw},
    seasonal_mascot::{self as actors, Layers, SeasonalMascot, View, planner::Options},
};
use driftdock_ipc::{DriftDockSettings, MascotKind, ParticleMode};
use snowhush_core::{
    geometry::{Rect, V2},
    simulation::{COLUMN_WIDTH, Mode, SnowSimulation, Sprite, WindowSurface},
};

pub const SHADER: &str = include_str!("season.metal");
pub const ATLASES: [(&[u8], u32, u32); 13] = [
    (actors::props::RGBA, 44, actors::props::COUNT),
    (include_bytes!("seasonal_mascot/fox_motion.bin"), 44, 132),
    (include_bytes!("seasonal_mascot/frog_motion.bin"), 44, 132),
    (include_bytes!("seasonal_mascot/cat_motion.bin"), 44, 132),
    (include_bytes!("seasonal_mascot/penguin_motion.bin"), 44, 132),
    (include_bytes!("seasonal_mascot/bee_motion.bin"), 44, 132),
    (include_bytes!("seasonal_mascot/hedgehog_motion.bin"), 44, 132),
    (include_bytes!("seasonal_mascot/chameleon_motion.bin"), 44, 132),
    (include_bytes!("seasonal_mascot/ghost_motion.bin"), 44, 132),
    (santa::ATLAS_RGBA, 44, santa::FRAME_COUNT),
    (santa::SCENES_ATLAS_RGBA, 44, santa::SCENES_FRAME_COUNT),
    (santa::SLEIGH_ATLAS_RGBA, 40, santa::SLEIGH_FRAME_COUNT),
    (santa::SPEECH_ATLAS_RGBA, 32, santa::SPEECH_FRAME_COUNT),
];

#[derive(Default, Debug, Clone, Copy)]
#[repr(C)]
pub struct Quad {
    pub rect: [f32; 4],   // centre x, bottom y, width, height
    pub paint: [f32; 4],  // rotation, opacity, program, texture index
    pub params: [f32; 4], // UV endpoints, tint/reveal, clock
}
impl Quad {
    fn sprite(s: SpriteDraw, atlas: usize, opacity: f32, tint: f32) -> Self {
        let n = ATLASES[atlas].2 as f32;
        let mut params = [s.frame as f32 / n, (s.frame + 1) as f32 / n, tint, 0.];
        if s.flip_x {
            params.swap(0, 1)
        }
        Self { rect: [s.x, s.y, s.width, s.height], paint: [s.angle, opacity, 0., atlas as f32], params }
    }
    fn effect(rect: [f32; 4], style: f32, alpha: f32, clock: f32) -> Self {
        Self { rect, paint: [0., alpha, style, 0.], params: [0., 0., 0., clock] }
    }
}

fn aura(out: &mut Vec<Quad>, a: Option<santa::AuraDraw>, t: f32) {
    if let Some(a) = a {
        out.push(Quad {
            rect: [a.x, a.y, a.width, a.height],
            paint: [0., 1., 16., 0.],
            params: [a.intensity, a.burst, f32::from(a.palette) * 100. + a.seed % 90., t],
        });
    }
}

fn compose(out: &mut Vec<Quad>, kind: MascotKind, layers: Layers) {
    if let Some([style, t, x, y, floor, k, opacity]) = layers.effect {
        let shadow = opacity.abs() * (1. - (y - floor).abs() / (88. * k)).clamp(0., 1.);
        if shadow > 0.01 {
            out.push(Quad::effect([x, floor - 6.5 * k, 69. * k, 13. * k], -1., shadow, t))
        }
        if opacity > 0.01 {
            out.push(Quad::effect([x, y - 29. * k, 114. * k, 114. * k], style, opacity, t))
        }
    }
    for layer in layers.items.into_iter().flatten() {
        let s = layer.sprite;
        let atlas = if layer.actor { actors::style(kind) as usize } else { 0 };
        let tint = if !layer.actor || s.frame >= 122 {
            0.
        } else if layers.reveal < 1. {
            20. + layers.reveal
        } else {
            layers.tint_mix
        };
        out.push(Quad::sprite(s, atlas, layer.alpha, tint));
    }
}

// Same deterministic camera and simulation time as render/skill_probe.rs.
pub fn reference(kind: MascotKind, i: usize) -> Vec<Quad> {
    let mut m = SeasonalMascot::new(73);
    m.view = View { size: [800., 480.], ceiling: 480., dock: true, rain: true, window_edge: 132., ..Default::default() };
    m.force = Some(i);
    let mut layers = Layers::default();
    for _ in 0..(actors::planner::skills(kind)[i].min * 30.) as usize {
        layers = m
            .step(kind, 1. / 60., Some(DockZone { left: 100., right: 700., top: 68. }), [0.; 4], Some((550., 170.)), true, SantaInput::default())
            .layers;
    }
    let mut out = Vec::new();
    compose(&mut out, kind, layers);
    out
}

pub struct Frame {
    pub size: [f32; 2],
    pub zone: DockZone,
    pub side: i8,
    pub dt: f32,
    pub pointer: (f32, f32),
    pub clicked: bool,
    pub hour: u32,
    pub now: u64,
    pub month: u32,
    pub top_inset: f32,
    pub weather: Option<(u8, bool)>,
    pub music: bool,
}
/// Retain only the terrain and lighting, never desktop pixels.
#[cfg(feature = "depth-ai")]
pub struct Wallpaper(snowhush_core::wallpaper::Terrain, snowhush_core::wallpaper::Light);

#[cfg(feature = "depth-ai")]
pub fn read_wallpaper(width: usize, height: usize, pixels: &[u8]) -> Option<Wallpaper> {
    if !(320..=8192).contains(&width) || !(240..=8192).contains(&height) || width * height > 12_000_000 || pixels.len() != width * height * 4 {
        return None;
    }
    let shown = snowhush_core::wallpaper::Shown { width, height, pixels: pixels.to_vec() };
    let scene = snowhush_depth::read(&shown, COLUMN_WIDTH).ok()?;
    Some(Wallpaper(scene.terrain, scene.light))
}

fn snow_light(sprite: &Sprite, size: [f32; 2], cells: (usize, usize), rgba: &[u8]) -> Option<[f32; 4]> {
    if sprite.scene < 0. || cells.0 == 0 || cells.1 == 0 {
        return Some([0.; 4]);
    }
    let x = ((sprite.position.x / size[0] * cells.0 as f32) as usize).min(cells.0 - 1);
    let y = (((1. - sprite.position.y / size[1]) * cells.1 as f32) as usize).min(cells.1 - 1);
    let pixel = &rgba[(y * cells.0 + x) * 4..][..4];
    // Nearer objects obscure distant snow. Keep a small tolerance at surface contacts.
    if pixel[3] as f32 / 255. > sprite.scene + 0.02 {
        return None;
    }
    Some([pixel[0] as f32 / 255., pixel[1] as f32 / 255., pixel[2] as f32 / 255., sprite.scene_light])
}

pub struct Scene {
    actor: SeasonalMascot,
    santa: Santa,
    sim: SnowSimulation,
    sprites: Vec<Sprite>,
    columns: Vec<f32>,
    output: Vec<Quad>,
    elapsed: f32,
    last_zone: [f32; 3],
    last_preview: Option<u64>,
    options: Options,
    last_config: Option<(u64, MascotKind)>,
    mode: Option<(ParticleMode, u32)>,
}
impl Scene {
    pub fn new(w: f32, h: f32, seed: u64) -> Self {
        Self {
            actor: SeasonalMascot::new(seed),
            santa: Santa::new(seed),
            sim: SnowSimulation::new(w, h, 0.),
            sprites: Vec::new(),
            columns: Vec::new(),
            output: Vec::new(),
            elapsed: 0.,
            last_zone: [0.; 3],
            last_preview: None,
            options: Options::default(),
            last_config: None,
            mode: None,
        }
    }

    #[cfg(feature = "depth-ai")]
    pub fn set_wallpaper(&mut self, wall: Option<&Wallpaper>) {
        self.sim.picture_depth = wall.is_some();
        self.sim.picture_frost = false;
        self.sim.set_picture(wall.map(|w| &w.0), wall.map(|w| &w.1));
        if wall.is_none() {
            self.sim.covers.clear();
        }
    }

    #[cfg(target_os = "macos")]
    pub fn foreground(&mut self, frames: &[[f32; 4]]) {
        self.sim.covers.clear();
        self.sim.covers.extend_from_slice(frames);
    }

    fn particles(&mut self, f: &Frame, mode: ParticleMode, intensity: u32) {
        if self.mode != Some((mode, intensity)) {
            self.mode = Some((mode, intensity));
            self.sim.set_mode(match mode {
                ParticleMode::Rain => Mode::Rain,
                ParticleMode::Blossom => Mode::Blossom,
                ParticleMode::Autumn => Mode::Autumn,
                _ => Mode::Snow,
            });
            self.sim.set_intensity(if mode == ParticleMode::None { 0. } else { intensity as f32 / 100. });
        }
        if mode == ParticleMode::None || intensity == 0 {
            return;
        }
        let z = f.zone;
        let edge = if f.side == 0 { [z.left, z.right, z.top] } else { [0.; 3] };
        if self.last_zone != edge {
            let surface = WindowSurface {
                id: -3,
                frame: Rect { x: z.left, y: z.top - 56., width: z.right - z.left, height: 56. },
                blockers: vec![],
                cover: vec![],
                corner_radius: 16.,
                corner_exponent: 2.5,
            };
            let empty = Default::default();
            self.sim.update_windows(if f.side == 0 { std::slice::from_ref(&surface) } else { &[] }, f.dt, &empty, &empty, false);
            self.last_zone = edge;
        }
        self.sim.step(f.dt, V2::new(f.pointer.0, f.pointer.1));
        self.columns.resize(self.sim.column_count(), 0.);
        for pile in self.sim.write_layers(&mut self.columns) {
            for i in 0..pile.count {
                let b = self.columns[pile.offset + pile.count + i];
                let h = self.columns[pile.offset + i] - b;
                if h > 0.1 {
                    self.output.push(Quad::effect(
                        [pile.origin.x + (i as f32 + 0.5) * COLUMN_WIDTH, pile.origin.y + b, COLUMN_WIDTH, h],
                        13.,
                        0.9,
                        mode as u8 as f32,
                    ));
                }
            }
        }
        self.sprites.resize(self.sim.sprite_count(), Sprite::default());
        let n = self.sim.write_sprites(&mut self.sprites);
        let (air, cells, _) = self.sim.picture_air();
        for p in &self.sprites[..n] {
            let s = p.size.max(0.6);
            let (style, w, h, a) = if p.rain[0] > 0. {
                (12., s * 1.6, s * 3. + p.velocity.length() * 0.015, (-p.velocity.x).atan2(p.velocity.y))
            } else if p.leaf[0] > 0. {
                (if p.petal > 0. { 11. } else { 10. }, s * 2., s * (0.6 + p.leaf[2].abs()), p.leaf[1])
            } else {
                (9., 2. * s, 2. * s, 0.)
            };
            let mut q = Quad::effect([p.position.x, p.position.y - h * 0.5, w, h], style, p.alpha, p.leaf[0]);
            if style == 9. && !air.is_empty() {
                let Some(light) = snow_light(p, f.size, cells, air) else {
                    continue;
                };
                q.params = light;
            }
            q.paint[0] = a;
            self.output.push(q);
        }
    }

    pub fn draw(&mut self, f: Frame, dd: &DriftDockSettings) -> &[Quad] {
        self.output.clear();
        if !dd.fx_enabled {
            return &self.output;
        }
        let [w, h] = f.size;
        let preset = &dd.active;
        self.elapsed += f.dt;
        let t = self.elapsed;
        let palette = driftdock_ipc::season_palette_index(&preset.id, preset.particle_mode);
        let summer = palette == driftdock_ipc::PALETTE_SUMMER && !(5..20).contains(&f.hour);
        let weather = f.weather.filter(|_| dd.weather_sync);
        let clear_night = weather == Some((driftdock_ipc::WEATHER_CLEAR, true));
        if (preset.aurora && summer) || (preset.garland && (clear_night || (preset.aurora && !(6..22).contains(&f.hour)))) {
            self.output.push(Quad {
                rect: [w * 0.5, h - 150., w, 150.],
                paint: [0., 1., 15., 0.],
                params: [if summer { 0.18 } else { 0.13 }, f32::from(palette), 0., t],
            });
        }
        if preset.garland {
            self.output.push(Quad {
                rect: [w * 0.5, h - f.top_inset - 34., w, 34.],
                paint: [0., 1., 14., 0.],
                params: [f32::from(palette), 1., 0., t],
            });
        }
        let mode = weather.map_or(preset.particle_mode, |(condition, _)| driftdock_ipc::weather_override_mode(condition, preset.particle_mode));
        self.particles(&f, mode, preset.intensity);
        let c = &dd.mascot_config;
        let mut kind = c.resolve(preset.mascot, f.now);
        if f.month == 10 && c.character_mode == driftdock_ipc::CharacterMode::SeasonalMix && preset.mascot == MascotKind::Fox {
            kind = MascotKind::Ghost
        }
        if kind == MascotKind::None || c.disabled_characters.contains(&kind) {
            return &self.output;
        }
        if self.last_config != Some((dd.revision, kind)) {
            self.options = Options::from_settings(dd, kind);
            self.last_config = Some((dd.revision, kind));
        }
        let preview = self.options.preview.filter(|(stamp, _)| self.last_preview.is_some_and(|last| last != *stamp)).map(|(_, i)| i);
        self.last_preview = Some(c.preview_at);
        let tuning = MascotTuning {
            scale: c.scale.clamp(65, 150) as f32 / 100.,
            speed: c.speed.clamp(50, 160) as f32 / 100.,
            magic_aura: c.magic_aura,
            aura_palette: driftdock_ipc::aura_style_index(&c.aura_style),
            speech_bubbles: c.speech_bubbles,
            snowball_roll: c.snowball_roll,
            sleigh_flights: c.sleigh_flights && f.side == 0,
        };
        let input = SantaInput { left_clicked: f.clicked, ..Default::default() };
        let view = View {
            size: f.size,
            monitor: [0, 0, w as i32, h as i32],
            side: f.side,
            hour: f.hour,
            rain: self.sim.raining(),
            dock: true,
            ceiling: if f.side == 0 { h } else { w },
            window_edge: f.zone.top + 64.,
            ..Default::default()
        };
        let local = view.local(f.pointer);
        let hover = [local.0, if (local.1 - f.zone.top).abs() < 55. { 1. } else { 0. }, 12., 80.];
        if kind == MascotKind::Santa {
            self.santa.set_tuning(tuning);
            let (width, height) = if f.side == 0 { (w, h) } else { (h, w) };
            self.santa.configure_moves(self.options.disabled, preview, width, height);
            let bar = (f.side == 0).then_some(santa::MenuBarZone { left: 0., right: w, bottom_y: h - 28., height: 28. });
            let result = self.santa.step_with_input(f.dt, width, height, Some(f.zone), bar, hover, Some(local), f.hour, f.music, input);
            if let Some((x, y)) = result.events.firework {
                self.sim.emit_santa_firework(x, y)
            }
            if let Some((x, y, r)) = result.events.snowball_pop {
                self.sim.emit_snowball_pop(x, y, r)
            }
            if let Some((x, r)) = result.events.scoop {
                self.sim.scoop_dock_snow(-3, x, r);
            }
            aura(
                &mut self.output,
                result.aura.map(|mut a| {
                    (a.x, a.y) = view.position((a.x, a.y));
                    a
                }),
                t,
            );
            for (sprite, atlas) in
                [(result.sleigh, 11), (result.prop, 10), (result.buddy, 10), (result.santa, 9), (result.scene, 10), (result.speech, 12)]
            {
                if let Some(mut s) = sprite {
                    if f.side != 0 {
                        view.fit(&mut s)
                    }
                    let alpha = if atlas == 9 { 1. - result.snowball.map_or(0., |b| b.opacity) } else { 1. };
                    self.output.push(Quad::sprite(s, atlas, alpha, 0.));
                }
            }
            if let Some(b) = result.snowball {
                let (x, y) = view.position((b.x, b.y));
                let size = b.diameter * 1.35;
                self.output.push(Quad {
                    rect: [x, y - (size - b.diameter) * 0.5, size, size],
                    paint: [0., b.opacity, 17., 0.],
                    params: [b.roll_angle, b.crack, b.growth, t],
                });
            }
        } else {
            self.actor.view = view;
            self.actor.set_tuning(tuning);
            self.actor.options = self.options;
            if preview.is_some() {
                self.actor.force = preview
            }
            let result = self.actor.step(kind, f.dt, Some(f.zone), hover, Some(f.pointer), f.music, input);
            aura(&mut self.output, result.aura, t);
            compose(&mut self.output, kind, result.layers);
        }
        &self.output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wallpaper_occludes_only_distant_flakes_and_samples_top_down() {
        let mut flake = Sprite { position: V2::new(0., 75.), scene: 0.3, scene_light: 0.8, ..Default::default() };
        let air = [255, 0, 0, 230, 0, 255, 0, 20];
        let sample = |s: &Sprite| snow_light(s, [100., 100.], (1, 2), &air);
        assert!(sample(&flake).is_none());
        flake.position.y = 25.;
        assert_eq!(sample(&flake), Some([0., 1., 0., 0.8]));
        flake.position.y = 75.;
        flake.scene = -1.;
        assert_eq!(sample(&flake), Some([0.; 4]));
    }

    #[cfg(feature = "depth-ai")]
    #[test]
    #[ignore = "CPU depth inference with embedded weights"]
    fn depth_wallpaper_end_to_end() {
        let mut rgbx = Vec::new();
        for y in 0..360 {
            for x in 0..640 {
                let edge = 150 + (x % 123) / 2;
                rgbx.extend_from_slice(if y < edge { &[160, 212, 240, 255] } else { &[48, 72, 48, 255] });
            }
        }
        let wall = read_wallpaper(640, 360, &rgbx).unwrap();
        let mut scene = Scene::new(640., 360., 1);
        scene.set_wallpaper(Some(&wall));
        let (pixels, (w, h), _) = scene.sim.picture_air();
        assert_eq!(pixels.len(), w * h * 4);
        assert!(pixels.chunks_exact(4).any(|p| p[3] > 32));
        scene.set_wallpaper(None);
        assert!(scene.sim.picture_air().0.is_empty());
    }
    #[test]
    fn all_88_reference_frames_have_finite_commands_and_valid_textures() {
        assert_eq!(size_of::<Quad>(), 48);
        assert!(SHADER.contains("seasonFragment"));
        let mut count = 0;
        for &kind in &driftdock_ipc::CHARACTERS[1..] {
            for i in 0..actors::planner::skills(kind).len() {
                let quads = reference(kind, i);
                assert!(!quads.is_empty(), "{kind:?} {i}");
                for q in quads {
                    assert!(q.rect.into_iter().chain(q.paint).chain(q.params).all(f32::is_finite));
                    let (data, h, n) = ATLASES[q.paint[3] as usize];
                    assert_eq!(data.len(), (40 * h * n * 4) as usize);
                    assert!(q.params[..2].iter().all(|u| (0.0..=1.0).contains(u)));
                }
                count += 1;
            }
        }
        assert_eq!(count, 88);
    }
    #[test]
    #[ignore = "requires decompressed 88-frame D3D11 reference"]
    fn atlas_coverage_against_d3d11() {
        // Independent CPU check of the vertex transform and nearest-neighbour UVs.
        // Compare composited alpha, including translucent props and the fading Chameleon.
        fn effect(q: Quad, u: f32, v: f32) -> f32 {
            let smooth = |a: f32, b: f32, x: f32| {
                let s = ((x - a) / (b - a)).clamp(0., 1.);
                s * s * (3. - 2. * s)
            };
            let (x, y) = (u * 2. - 1., v * 2. - 1.);
            let rr = x * x + y * y;
            let mask = 1. - smooth(0.60, 0.98, rr);
            let id = q.paint[2] as i32;
            if id < 0 {
                return 0.36 * (-3.8 * rr).exp() * mask;
            }
            let t = q.params[3];
            let mut a = (-4.2 * rr).exp() * (0.22 + 0.055 * (t * if id == 8 { 5. } else { 2. }).sin());
            for j in 0..5 {
                let j = j as f32;
                let f = (t * 0.52 + j * 0.211).fract();
                let (s, c) = (j * 2.4 + t * 0.84).sin_cos();
                let (cx, cy) = match id {
                    2 => (0.73 * (j - 2.) * 0.5, 0.57 - 2.6 * f * (1. - f)),
                    1 | 3 | 4 => (0.59 * c, 1.38 * f - 0.69),
                    8 => (0.65 * s, 0.55 - f),
                    _ => (0.59 * c, 0.47 * s),
                };
                let (dx, dy) = (x - cx, y - cy);
                let (px, py) = ((dx * c - dy * s).abs(), (dy * c + dx * s).abs());
                let d = match id {
                    1 | 3 => (px * 15.).hypot(py * 29.),
                    2 | 8 => (px.hypot(py) - 0.045).abs() * 42.,
                    6 => px * 46. + py * 10.,
                    _ => (px * 51. + py * 10.).min(py * 51. + px * 10.),
                };
                a += (1. - smooth(0.42, 1., d)) * (std::f32::consts::PI * f).sin() * 0.9;
            }
            a.clamp(0., 1.) * mask
        }
        use std::io::Read;
        let mut file = std::fs::File::open(std::env::var("DRIFTDOCK_REFERENCE").unwrap()).unwrap();
        let mut expected = vec![0u8; 800 * 480 * 4];
        let mut lowest = 1.0_f32;
        for &actor in &driftdock_ipc::CHARACTERS[1..] {
            for i in 0..11 {
                file.read_exact(&mut expected).unwrap();
                let mut mask = vec![0.0f32; 800 * 480];
                for q in reference(actor, i) {
                    let [x, y, w, h] = q.rect;
                    let r = w.hypot(h) * 0.5;
                    let cy = y + h * 0.5;
                    let (sn, cs) = q.paint[0].sin_cos();
                    let (pixels, rows, frames) = ATLASES[q.paint[3] as usize];
                    let cols = frames * 40;
                    for row in (cy - r) as usize..((cy + r).ceil() as usize).min(480) {
                        for col in (x - r) as usize..((x + r).ceil() as usize).min(800) {
                            let dx = col as f32 + 0.5 - x;
                            let dy = row as f32 + 0.5 - cy;
                            let u = 0.5 + (dx * cs + dy * sn) / w;
                            let v = 0.5 + (dx * sn - dy * cs) / h;
                            if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                                continue;
                            }
                            let [a, b, tint, _] = q.params;
                            let v = if tint >= 20. { v + tint - 21. } else { v };
                            if v < 0. {
                                continue;
                            }
                            let sx = (((a + (b - a) * u) * cols as f32) as u32).min(cols - 1);
                            let sy = ((v * rows as f32) as u32).min(rows - 1);
                            let alpha = if q.paint[2] == 0. { pixels[((sy * cols + sx) * 4 + 3) as usize] as f32 / 255. } else { effect(q, u, v) }
                                * q.paint[1];
                            let dest = &mut mask[(479 - row) * 800 + col];
                            *dest = (255. * alpha + *dest * (1. - alpha)).round();
                        }
                    }
                }
                let (mut union, mut intersection) = (0, 0);
                for (a, b) in mask.iter().zip(expected.chunks_exact(4)) {
                    union += a.max(b[3] as f32) as usize;
                    intersection += a.min(b[3] as f32) as usize;
                }
                let iou = intersection as f32 / union as f32;
                assert!(iou > 0.90, "{actor:?} {i}: {iou}");
                lowest = lowest.min(iou);
            }
        }
        println!("88 frames, minimum weighted alpha IoU {lowest:.4}");
    }
    #[test]
    fn seasonal_lighting_tracks_clock_and_obeys_toggles_without_a_mascot() {
        let mut scene = Scene::new(800., 480., 14);
        let mut dd = DriftDockSettings::default();
        dd.active.mascot = MascotKind::None;
        dd.active.intensity = 0;
        dd.active.garland = true;
        dd.active.aurora = true;
        let frame = |hour| Frame {
            size: [800., 480.],
            zone: DockZone { left: 60., right: 400., top: 68. },
            side: 0,
            dt: 0.03,
            pointer: (0., 0.),
            clicked: false,
            hour,
            now: 0,
            month: 1,
            top_inset: 32.,
            weather: None,
            music: false,
        };
        let night = scene.draw(frame(22), &dd);
        assert_eq!(night.len(), 2);
        assert_eq!(night[0].params[0], 0.13);
        assert_eq!(night[1].rect[1], 414.);
        assert_eq!(scene.draw(frame(6), &dd).len(), 1);
        dd.active.garland = false;
        assert!(scene.draw(frame(23), &dd).is_empty());
        dd.active.id = "summer".into();
        assert_eq!(scene.draw(frame(20), &dd)[0].params[0], 0.18);
        assert!(scene.draw(frame(5), &dd).is_empty());
        dd.active.aurora = false;
        assert!(scene.draw(frame(20), &dd).is_empty());
        dd.active.id = "spring".into();
        dd.active.garland = true;
        dd.active.particle_mode = ParticleMode::Blossom;
        dd.weather_sync = true;
        let wet = |c| Frame { weather: Some((c, true)), ..frame(15) };
        assert_eq!(scene.draw(wet(driftdock_ipc::WEATHER_CLEAR), &dd).len(), 2);
        for (c, expected) in [(driftdock_ipc::WEATHER_RAIN, ParticleMode::Rain), (driftdock_ipc::WEATHER_SNOW, ParticleMode::Snow)] {
            scene.draw(wet(c), &dd);
            assert_eq!(scene.mode.unwrap().0, expected);
        }
        scene.draw(frame(15), &dd);
        assert_eq!(scene.mode.unwrap().0, ParticleMode::Blossom);
        dd.weather_sync = false;
        scene.draw(wet(driftdock_ipc::WEATHER_RAIN), &dd);
        assert_eq!(scene.mode.unwrap().0, ParticleMode::Blossom);
    }
    #[test]
    fn seasons_sides_pause_and_restart() {
        for side in [-1, 0, 1] {
            let mut s = Scene::new(800., 480., 73);
            let mut dd = DriftDockSettings::default();
            let frame = || Frame {
                size: [800., 480.],
                zone: DockZone { left: 60., right: 400., top: 68. },
                side,
                dt: 0.03,
                pointer: (160., 70.),
                clicked: false,
                hour: 15,
                now: 0,
                month: 7,
                top_inset: 24.,
                weather: None,
                music: false,
            };
            for preset in driftdock_ipc::SeasonPreset::builtins().into_iter().filter(|p| p.particle_mode != ParticleMode::None) {
                dd.active = preset;
                for _ in 0..120 {
                    s.draw(frame(), &dd);
                }
                assert!(s.draw(frame(), &dd).iter().any(|q| (9.0..=13.0).contains(&q.paint[2])));
                dd.fx_enabled = false;
                assert!(s.draw(frame(), &dd).is_empty());
                dd.fx_enabled = true;
            }
        }
    }
}

//! Interactive seasonal pixel-art mascots for Autumn (Ginger Fox), Spring (Sakura Cat),
//! and Summer (Umbrella Frog) — rendered on the same GPU sprite pipeline as Santa.

pub mod bee;
mod cat;
pub mod chameleon;
#[cfg(windows)]
pub mod demo;
mod fox;
mod frog;
pub mod ghost;
pub mod hedgehog;
pub mod penguin;
pub mod planner;
pub mod props;
mod scene;
use driftdock_ipc::MascotKind;
use planner::{Bag, Context, Options, skills};
use scene::*;
pub use scene::{Layers, View};

use crate::santa::{AuraDraw, DockZone, MascotTuning, SantaInput, SpriteDraw, dock_wave, inset_span};

pub const SEASONAL_FRAME_W: u32 = 40;
pub const SEASONAL_FRAME_H: u32 = 44;
pub const SEASONAL_FRAME_COUNT: u32 = 8;
pub const SEASONAL_ATLAS_W: u32 = SEASONAL_FRAME_W * SEASONAL_FRAME_COUNT;
pub const SEASONAL_ATLAS_H: u32 = SEASONAL_FRAME_H;

pub const FOX_ATLAS_RGBA: &[u8] = include_bytes!("fox_atlas.bin");
pub const CAT_ATLAS_RGBA: &[u8] = include_bytes!("cat_atlas.bin");
pub const FROG_ATLAS_RGBA: &[u8] = include_bytes!("frog_atlas.bin");

const _: () = assert!(FOX_ATLAS_RGBA.len() == (SEASONAL_ATLAS_W * SEASONAL_ATLAS_H * 4) as usize);
const _: () = assert!(CAT_ATLAS_RGBA.len() == (SEASONAL_ATLAS_W * SEASONAL_ATLAS_H * 4) as usize);
const _: () = assert!(FROG_ATLAS_RGBA.len() == (SEASONAL_ATLAS_W * SEASONAL_ATLAS_H * 4) as usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mood {
    Walk,
    Rest,
    Jump,
    Petted,
    Dance,
    Scene(usize),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SeasonalMascotOut {
    pub layers: Layers,
    pub aura: Option<AuraDraw>,
    pub draw: Option<(MascotKind, SpriteDraw)>,
    pub firework: Option<(f32, f32)>,
    pub lively: bool,
    pub dirty: bool,
}

// Retain the original art as checked reference strips for the frame comparisons.
const _: () = {
    assert!(bee::ATLAS.len() == FOX_ATLAS_RGBA.len());
    assert!(ghost::ATLAS.len() == FOX_ATLAS_RGBA.len());
    assert!(penguin::ATLAS.len() == FOX_ATLAS_RGBA.len());
    assert!(hedgehog::ATLAS.len() == FOX_ATLAS_RGBA.len());
    assert!(chameleon::ATLAS.len() == FOX_ATLAS_RGBA.len());
};
pub fn style(kind: MascotKind) -> u32 {
    match kind {
        MascotKind::Fox => 1,
        MascotKind::Frog => 2,
        MascotKind::Cat => 3,
        MascotKind::Penguin => 4,
        MascotKind::Bee => 5,
        MascotKind::Hedgehog => 6,
        MascotKind::Chameleon => 7,
        MascotKind::Ghost => 8,
        _ => 0,
    }
}
pub struct SeasonalMascot {
    response: f32,
    phrase: usize,
    pub view: View,
    pub options: Options,
    pub force: Option<usize>,
    kind: MascotKind,
    bags: [Bag; driftdock_ipc::CHARACTERS.len()],
    tint: u32,
    apples: u8,
    deposited: bool,
    duration: f32,
    start: f32,
    target: (f32, f32),
    particle: Option<(f32, f32)>,
    pointer: Option<(f32, f32)>,
    idle: f32,
    was_raining: bool,
    forced: bool,
    x: f32,
    y_off: f32,
    vy: f32,
    facing: f32,
    mood: Mood,
    mood_timer: f32,
    anim: f32,
    rng: u64,
    initialized: bool,
    scratch_energy: f32,
    last_cursor_x: Option<f32>,
    last_cursor_dir: f32,
    wave_armed: bool,
    landing: f32,
    last_click_ago: f32,
    aura_intensity: f32,
    aura_burst: f32,
    aura_timer: f32,
    aura_active: f32,
    tuning: MascotTuning,
}

impl SeasonalMascot {
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            view: View::default(),
            options: Options::default(),
            force: None,
            response: 0.,
            phrase: 0,
            kind: MascotKind::None,
            bags: std::array::from_fn(|_| Bag::default()),
            tint: 0,
            apples: 0,
            deposited: false,
            duration: 4.5,
            start: 0.,
            target: (0., 0.),
            particle: None,
            pointer: None,
            idle: 0.,
            was_raining: false,
            forced: false,
            x: 0.0,
            y_off: 0.0,
            vy: 0.0,
            facing: 1.0,
            mood: Mood::Walk,
            mood_timer: 4.5,
            anim: 0.0,
            rng: seed ^ 0x9E37_79B9_7F4A_7C15,
            initialized: false,
            scratch_energy: 0.0,
            last_cursor_x: None,
            last_cursor_dir: 0.0,
            wave_armed: true,
            landing: 0.0,
            last_click_ago: 9.0,
            aura_intensity: 0.0,
            aura_burst: 0.0,
            aura_timer: 5.5,
            aura_active: 0.0,
            tuning: MascotTuning::default(),
        }
    }

    pub fn cancel(&mut self) {
        self.initialized = false;
        self.mood = Mood::Rest;
        self.mood_timer = 0.;
        self.y_off = 0.;
        self.vy = 0.;
        self.force = None;
        self.pointer = None;
        self.scratch_energy = 0.;
        self.last_cursor_x = None;
        self.forced = false;
    }

    pub fn target_origin(&self) -> (f32, bool) {
        (self.x, self.mood_timer <= 0.12 || self.force.is_some())
    }

    pub fn set_tuning(&mut self, tuning: MascotTuning) {
        self.tuning = tuning;
    }

    fn next_f32(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        ((self.rng >> 40) as f32) / ((1u32 << 24) as f32)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        kind: MascotKind,
        dt: f32,
        dock: Option<DockZone>,
        dock_hover: [f32; 4],
        cursor: Option<(f32, f32)>,
        music_playing: bool,
        input: SantaInput,
    ) -> SeasonalMascotOut {
        let classic = matches!(kind, MascotKind::Fox | MascotKind::Cat | MascotKind::Frog);
        if matches!(kind, MascotKind::None | MascotKind::Santa) {
            return SeasonalMascotOut::default();
        }
        if self.kind != kind {
            if self.kind != MascotKind::None {
                let force = self.force;
                self.cancel();
                self.force = force;
            }
            self.kind = kind;
        }
        let Some(zone) = dock else {
            let dirty = self.initialized;
            self.cancel();
            return SeasonalMascotOut { dirty, ..Default::default() };
        };
        let style = style(kind);
        let list = skills(kind);
        let cursor = cursor.map(|c| self.view.local(c));
        let delta = cursor.zip(self.pointer).map_or(0., |((x, y), (a, b))| (x - a).hypot(y - b));
        self.idle = if delta > 0.5 || input.left_clicked { 0. } else { self.idle + dt };
        self.pointer = cursor;
        let ctx = Context {
            hour: self.view.hour,
            rain: self.view.rain,
            music: music_playing,
            dock: self.view.dock,
            near: cursor.is_some_and(|(x, y)| x >= zone.left && x <= zone.right && (y - zone.top).abs() < 95. && delta > 0. && delta < 8.),
            idle: self.idle,
            fast: delta > 20.,
            ..Default::default()
        };
        let scale = self.tuning.scale.clamp(0.65, 1.50);
        let (min_x, max_x) = inset_span(zone.left, zone.right, 26.0 * scale + 10.0);
        if !self.initialized {
            self.x = (min_x + max_x) * 0.5;
            self.initialized = true;
            if !classic || !self.options.allows(0) {
                self.mood_timer = 0.;
            }
        }
        self.x = self.x.clamp(min_x, max_x);

        let real_dt = dt.clamp(0.0, 0.05);
        let dt = real_dt * self.tuning.speed.clamp(0.5, 1.6);
        self.landing *= (-dt * 16.0).exp();
        self.anim += dt;
        self.mood_timer -= dt;
        let slot = driftdock_ipc::CHARACTERS.iter().position(|k| *k == kind).expect("registered season actor");
        for bag in &mut self.bags {
            bag.tick(real_dt);
        }
        let was = self.mood;
        self.last_click_ago = (self.last_click_ago + real_dt).min(9.0);
        self.scratch_energy = (self.scratch_energy - real_dt * 1.4).max(0.0);
        self.aura_burst = (self.aura_burst - dt * 0.85).max(0.0);

        let mut firework = None;

        // Use the glass edge profile, with hysteresis so a hovering
        // pointer cannot keep re-triggering jumps near the threshold.
        let (hover_lift, _) = dock_wave(self.x, dock_hover);
        if hover_lift < 4.0 {
            self.wave_armed = true;
        } else if hover_lift > 10.0 && self.wave_armed && classic && self.options.allows(2) {
            self.wave_armed = false;
            if self.y_off <= 0.0 && matches!(self.mood, Mood::Walk | Mood::Rest) {
                self.mood = Mood::Jump;
                self.mood_timer = 0.72;
                self.vy = 165.0;
            }
        }

        // Cursor hit-testing (click, double-click within 0.45s, brush petting)
        let mascot_y = zone.top + hover_lift + self.y_off;
        if let Some((cx, cy)) = cursor {
            let hit = (cx - self.x).abs() <= 28.0 * scale && cy >= mascot_y - 4.0 && cy <= mascot_y + 56.0 * scale;
            if hit && style > 0 && self.options.disabled != u32::MAX {
                if input.left_clicked || (self.response <= 0. && self.last_cursor_x.is_none()) {
                    self.response = if input.left_clicked { 2.1 } else { 1.35 };
                    self.phrase = if input.left_clicked {
                        (self.phrase + 1) % 5
                    } else if music_playing {
                        2
                    } else if !(6..22).contains(&self.view.hour) {
                        3
                    } else {
                        0
                    };
                    self.aura_burst = 0.9;
                    if input.left_clicked && !classic {
                        self.vy = 160.;
                    }
                }
            }
            if hit {
                if input.left_clicked && classic && self.options.allows(4) {
                    if self.last_click_ago <= 0.45 {
                        self.mood = Mood::Dance;
                        self.mood_timer = 3.2;
                        self.vy = 195.0;
                        firework = Some((self.x, mascot_y + 42.0 * scale));
                        self.aura_burst = 1.0;
                        self.last_click_ago = 9.0;
                    } else {
                        self.mood = Mood::Dance;
                        self.mood_timer = 2.6;
                        self.vy = 145.0;
                        self.aura_burst = 0.75;
                        self.last_click_ago = 0.0;
                    }
                } else if let Some(prev_x) = self.last_cursor_x {
                    let dx = cx - prev_x;
                    if dx.abs() > 3.5 {
                        let dir = dx.signum();
                        if self.last_cursor_dir != 0.0 && dir != self.last_cursor_dir {
                            self.scratch_energy += 1.0;
                            if self.scratch_energy >= 2.2 && classic && self.options.allows(3) {
                                self.mood = Mood::Petted;
                                self.mood_timer = 2.4;
                                self.scratch_energy = 0.0;
                            }
                        }
                        self.last_cursor_dir = dir;
                    }
                }
                self.last_cursor_x = Some(cx);
            } else {
                self.last_cursor_x = None;
                self.last_cursor_dir = 0.0;
            }
        }

        if self.mood != was {
            let i = match self.mood {
                Mood::Jump => 2,
                Mood::Petted => 3,
                _ => 4,
            };
            self.bags[slot].record(i, &list[i]);
            self.forced = false;
        }
        let active = match self.mood {
            Mood::Walk => 0,
            Mood::Rest => 1,
            Mood::Jump => 2,
            Mood::Petted => 3,
            Mood::Dance => 4,
            Mood::Scene(i) => i,
        };
        let abort = !self.forced
            && (!self.options.allows(active) || (kind == MascotKind::Frog && matches!(active, 5 | 10) && self.was_raining && !ctx.rain));
        self.was_raining = ctx.rain;
        if self.force.is_some() || self.mood_timer <= 0. || abort {
            let force = self.force.take().filter(|&i| i < list.len() && self.options.allows(i));
            self.forced = force.is_some();
            let roll = self.next_f32();
            let selected = force.or_else(|| self.bags[slot].next(list, ctx, self.options, roll));
            self.y_off = 0.;
            self.vy = 0.;
            if let Some(i) = selected {
                let s = &list[i];
                self.duration = mix(s.min, s.max, self.next_f32());
                self.mood_timer = self.duration;
                self.start = self.x;
                if kind == MascotKind::Chameleon && i == 0 {
                    self.tint = chameleon::sample(self.view, self.x, zone.top);
                }
                self.particle = self.view.particle.map(|p| self.view.local(p));
                self.target = cursor.unwrap_or((self.x + 80., zone.top));
                self.mood = match i {
                    _ if !classic => Mood::Scene(i),
                    0 => {
                        if self.next_f32() < 0.35 {
                            self.facing = -self.facing;
                        }
                        Mood::Walk
                    }
                    1 => Mood::Rest,
                    2 => {
                        self.vy = 165.;
                        Mood::Jump
                    }
                    3 => Mood::Petted,
                    4 => {
                        self.vy = 145.;
                        Mood::Dance
                    }
                    _ => Mood::Scene(i),
                };
            } else {
                self.mood = Mood::Rest;
                self.mood_timer = 1.;
            }
        }

        // Physics for joyful hops
        if self.y_off > 0.0 || self.vy > 0.0 {
            self.y_off += (self.vy - 260.0 * dt) * dt;
            self.vy -= 520.0 * dt;
            if self.y_off <= 0.0 {
                self.landing = (-self.vy / 180.0).clamp(0.0, 1.0);
                self.y_off = 0.0;
                self.vy = 0.0;
            }
        }

        // Mood state machine
        match self.mood {
            Mood::Walk => {
                let speed = match kind {
                    MascotKind::Fox => 44.0,
                    MascotKind::Cat => 34.0,
                    MascotKind::Frog => 38.0,
                    _ => 36.0,
                };
                self.x = (self.x + self.facing * speed * dt).clamp(min_x, max_x);
                if self.x <= min_x + 2.0 {
                    self.facing = 1.0;
                } else if self.x >= max_x - 2.0 {
                    self.facing = -1.0;
                }
                // Frog makes tiny rhythmic hops while moving
                if kind == MascotKind::Frog && self.y_off <= 0.0 && (self.anim * 3.8).sin() > 0.92 {
                    self.vy = 92.0;
                }
            }
            Mood::Dance => {
                if self.y_off <= 0.0 && (self.anim * 7.0).sin() > 0.85 {
                    self.vy = 95.0;
                }
            }
            Mood::Rest | Mood::Jump | Mood::Petted | Mood::Scene(_) => {}
        }

        let frame = match self.mood {
            Mood::Walk => ((self.anim * 6.5) as u32) % 4,
            Mood::Rest | Mood::Scene(_) => 1,
            Mood::Jump => {
                if self.vy > 0.0 {
                    4
                } else {
                    5
                }
            }
            Mood::Petted => 6,
            Mood::Dance => {
                if ((self.anim * 5.0) as u32).is_multiple_of(2) {
                    7
                } else {
                    4
                }
            }
        };

        let (lift, slope) = dock_wave(self.x, dock_hover);
        let grounded = (1.0 - self.y_off / 8.0).clamp(0.0, 1.0);
        let sway = match self.mood {
            Mood::Dance => (self.anim * 8.0).sin() * 0.08,
            Mood::Petted => (self.anim * 6.0).sin() * 0.045,
            _ => 0.0,
        };
        let breathe = if self.mood == Mood::Rest { 0.015 * (self.anim * 3.2).sin() } else { 0.0 };
        let stretch = 1.0 + breathe + 0.035 * (self.vy / 180.0).clamp(0.0, 1.0) - 0.085 * self.landing;
        let draw = SpriteDraw {
            x: self.x,
            y: zone.top + lift + self.y_off - 3.0 * scale,
            width: 52.0 * scale / stretch,
            height: 57.0 * scale * stretch,
            frame,
            flip_x: self.facing < 0.0,
            angle: sway + slope.atan() * 0.45 * grounded,
        };

        let mut scene = Scene {
            view: self.view,
            t: (1. - self.mood_timer / self.duration).clamp(0., 1.),
            x: self.start.clamp(min_x, max_x),
            y: zone.top - 3. * scale,
            left: min_x,
            right: max_x,
            scale,
            target: if matches!((kind, self.mood), (MascotKind::Bee, Mood::Scene(1)) | (MascotKind::Hedgehog, Mood::Scene(7))) {
                cursor.unwrap_or(self.target)
            } else {
                self.target
            },
            particle: self.particle,
            body: draw,
            alpha: 1.,
            back: Layers::default(),
            front: Layers::default(),
            uk: self.options.ukrainian,
            tint: self.tint,
        };
        if kind == MascotKind::Hedgehog {
            if matches!(self.mood, Mood::Scene(8)) && scene.t >= 0.95 && !self.deposited {
                self.apples = (self.apples + 1).min(8);
                self.deposited = true;
            }
            if !matches!(self.mood, Mood::Scene(8)) || scene.t < 0.5 {
                self.deposited = false;
            }
            for a in 0..self.apples {
                scene.prop(props::Prop::Apple, min_x + (a % 4) as f32 * 14. * scale, zone.top + (a / 4) as f32 * 14. * scale, 17., 18.);
            }
        }
        if let Mood::Scene(i) = self.mood {
            scene.body.x = scene.x;
            scene.body.y = scene.y;
            if !classic {
                scene.body.frame = (self.anim * 5.) as u32 % 8;
            }
            match kind {
                MascotKind::Fox => fox::draw(&mut scene, i),
                MascotKind::Frog => frog::draw(&mut scene, i),
                MascotKind::Cat => cat::draw(&mut scene, i),
                MascotKind::Penguin => penguin::draw(&mut scene, i),
                MascotKind::Hedgehog => hedgehog::draw(&mut scene, i),
                MascotKind::Bee => bee::draw(&mut scene, i),
                MascotKind::Chameleon => chameleon::draw(&mut scene, i),
                MascotKind::Ghost => ghost::draw(&mut scene, i),
                _ => {}
            }
            self.x = scene.body.x.clamp(min_x, max_x);
        }
        if self.tuning.speech_bubbles && matches!(self.mood, Mood::Scene(10)) && kind == MascotKind::Fox && scene.t > 0.4 && scene.t < 0.7 {
            scene.prop(props::Prop::Zzz, scene.body.x + 13. * scale, scene.body.y + 44. * scale, 23., 22.);
        }
        if style == 0 && self.tuning.speech_bubbles && matches!(self.mood, Mood::Petted) && self.mood_timer > 0.5 {
            let caption = match (kind, scene.uk) {
                (MascotKind::Frog, true) => props::Prop::Kva,
                (MascotKind::Frog, false) => props::Prop::Ribbit,
                (MascotKind::Cat, true) => props::Prop::Miau,
                (MascotKind::Cat, false) => props::Prop::Meow,
                (MascotKind::Fox, true) => props::Prop::FoxUa,
                (MascotKind::Fox, false) => props::Prop::Yip,
                (_, true) => props::Prop::Vit,
                _ => props::Prop::Hi,
            };
            scene.prop(caption, scene.body.x, scene.body.y + scene.body.height, 47., 35.);
        }
        self.response = (self.response - real_dt).max(0.);
        let mut fx = None;
        if style > 0 && scene.alpha > 0. {
            let action = match self.mood {
                Mood::Scene(i) => i,
                Mood::Walk => 0,
                Mood::Rest => 1,
                Mood::Jump => 2,
                Mood::Petted => 3,
                Mood::Dance => 4,
            };
            let t = match self.mood {
                Mood::Jump => 1. - self.mood_timer / 0.72,
                Mood::Petted => 1. - self.mood_timer / 2.4,
                Mood::Dance => 1. - self.mood_timer / 3.2,
                _ => scene.t,
            }
            .clamp(0., 1.);
            let idle = matches!(self.mood, Mood::Rest);
            let walking = matches!(self.mood, Mood::Walk);
            let phase_frame = (t * 10.).min(9.) as u32;
            let frame = if walking { (self.anim * 13.) as u32 % 12 } else { 12 + action as u32 * 10 + phase_frame };
            scene.body.frame = frame;
            let k = scale;
            let beat = (self.anim * 12.).sin();
            let pulse = if music_playing { 0.044 * beat } else { 0. };
            let squash = if walking || idle {
                0.
            } else {
                0.085 * arc(phase(t, 0., 0.17)) - 0.07 * arc(phase(t, 0.17, 0.48)) + 0.08 * arc(phase(t, 0.79, 1.))
            };
            scene.body.height *= 1. - squash + pulse;
            scene.body.width *= 1. + squash * 0.68;
            scene.body.angle += pulse + 0.055 * beat * self.response.min(1.);
            if !classic {
                scene.body.y += self.y_off;
            }
            let motion = !idle && !walking;
            let (cx, cy) = self.view.position((scene.body.x, scene.body.y));
            let (_, floor) = self.view.position((scene.body.x, scene.y));
            let alpha = if self.tuning.magic_aura { scene.alpha } else { -scene.alpha };
            fx = Some([style as f32, self.anim, cx, cy, floor, k, alpha]);
            if (motion || walking) && cy + scene.body.height <= self.view.size[1] {
                let direction = if scene.body.flip_x { 1. } else { -1. };
                for n in 1..=3 {
                    let u = (self.anim * 1.35 + n as f32 / 3.).fract();
                    let a = arc(u) * scene.alpha * 0.75;
                    let x = scene.body.x + direction * k * (14. + 32. * u);
                    let y = scene.body.y + k * (4. + 12. * arc(u) + n as f32 * 2.);
                    if style == 8 {
                        let mut sprite = scene.body;
                        sprite.x = x;
                        sprite.y = y;
                        scene.back.push(Layer { sprite, alpha: a * 0.25, actor: true });
                    } else {
                        use props::Prop::*;
                        let prop = match style {
                            1 => Leaf,
                            2 => Drop,
                            3 => Petal,
                            4 => Snow,
                            7 => Bubble,
                            _ => Spark,
                        };
                        scene.layer(prop, x, y, 9., if style == 6 { 16. } else { 10. }, u * 5., a, false);
                    }
                }
            }
            let moment = motion && (0.18..0.36).contains(&t);
            let room = cy + scene.body.height + 40. * k < self.view.size[1] && scene.body.height > 38. * k;
            if room && self.tuning.speech_bubbles && (self.response > 0. || moment) && scene.alpha > 0.8 {
                let phrase = if self.response > 0. {
                    self.phrase
                } else if music_playing && action.is_multiple_of(3) {
                    2
                } else if !(6..22).contains(&self.view.hour) {
                    (action + 3) % 5
                } else {
                    action % 5
                };
                let mut sprite = scene.body;
                sprite.frame = 122 + phrase as u32 + if scene.uk { 0 } else { 5 };
                if self.view.side == 0 {
                    sprite.x += k * 25.;
                    sprite.y += scene.body.height;
                } else {
                    sprite.x += k * 54.;
                    sprite.y += k * 28.;
                }
                sprite.width = 84. * k;
                sprite.height = 38. * k;
                sprite.angle = 0.;
                sprite.flip_x = false;
                scene.front.push(Layer { sprite, alpha: 1., actor: true });
            }
        }
        let (body, mut layers) = scene.finish(kind);
        layers.effect = fx;
        if kind == MascotKind::Fox && self.mood == Mood::Scene(5) && self.view.side == 0 {
            layers.reveal = ease(phase(1. - self.mood_timer / self.duration, 0.45, 0.57));
            if self.mood_timer / self.duration > 0.55 {
                layers.reveal = 1.;
            }
        } else {
            layers.reveal = 1.;
        }
        if kind == MascotKind::Chameleon && self.mood == Mood::Scene(0) {
            let t = 1. - self.mood_timer / self.duration;
            let blend = ease(phase(t, 0.04, 0.38)) * (1. - ease(phase(t, 0.68, 0.99)));
            layers.tint_mix = 10. + self.tint as f32 + blend * 0.9;
        }
        let draw = body.map_or(draw, |b| b.1);
        let firework = firework.map(|p| self.view.position(p));
        let aura = if self.tuning.magic_aura && body.is_some() {
            if self.aura_active > 0.0 {
                self.aura_active = (self.aura_active - dt).max(0.0);
            } else {
                self.aura_timer -= dt;
                if self.aura_timer <= 0.0 {
                    self.aura_active = 3.8;
                    self.aura_timer = 14.0 + self.next_f32() * 9.0;
                }
            }
            let target = if self.aura_burst > 0.08 {
                1.0
            } else if matches!(self.mood, Mood::Dance | Mood::Petted) {
                0.86
            } else if self.aura_active > 0.0 {
                0.70
            } else {
                0.0
            };
            let rate = if target > self.aura_intensity { 3.2 } else { 1.7 };
            self.aura_intensity += (target - self.aura_intensity) * (1.0 - (-dt * rate).exp());
            if self.aura_intensity > 0.01 {
                let sz = 120.0 * scale;
                Some(AuraDraw {
                    x: draw.x,
                    y: draw.y - sz * 0.22,
                    width: sz * 1.12,
                    height: sz,
                    intensity: self.aura_intensity,
                    burst: self.aura_burst,
                    seed: 7.3,
                    palette: self.tuning.aura_palette,
                })
            } else {
                None
            }
        } else {
            self.aura_intensity = 0.0;
            self.aura_burst = 0.0;
            None
        };

        SeasonalMascotOut {
            aura,
            draw: body,
            layers,
            firework,
            lively: !matches!(self.mood, Mood::Rest) || self.y_off > 0.0 || aura.is_some(),
            dirty: true,
        }
    }
}

#[cfg(test)]
mod checks;

#[cfg(test)]
mod tests {
    use super::*;

    fn zone() -> DockZone {
        DockZone { left: 200.0, right: 1000.0, top: 84.0 }
    }

    #[test]
    fn mascot_follows_glass_and_keeps_real_time_clicks_at_any_speed() {
        for speed in [0.5, 1.6] {
            let mut m = SeasonalMascot::new(1);
            m.set_tuning(MascotTuning { speed, scale: 1.5, aura_palette: 4, ..Default::default() });
            let narrow = Some(DockZone { left: 152.0, right: 232.0, top: 72.0 });
            let wave = [142.0, 0.5, 24.0, 100.0];
            let out = m.step(MascotKind::Cat, 0.016, narrow, wave, None, false, SantaInput::default());
            let sprite = out.draw.unwrap().1;
            assert_eq!((sprite.x, sprite.y, sprite.width), (192.0, 73.5, 78.0));
            for i in 0..=7 {
                let click = SantaInput { left_clicked: i == 0 || i == 7, ..Default::default() };
                let out = m.step(MascotKind::Cat, 0.05, narrow, wave, Some((225.0, 145.0)), false, click);
                assert_eq!(out.firework.is_some(), i == 7);
                assert_eq!(out.aura.unwrap().palette, 4);
            }
            m.set_tuning(MascotTuning { magic_aura: false, ..Default::default() });
            let out = m.step(MascotKind::Cat, 0.016, narrow, wave, None, false, SantaInput::default());
            assert!(out.aura.is_none());
        }
    }

    #[test]
    fn seasonal_mascots_walk_jump_and_react_to_clicks_and_petting() {
        let mut m = SeasonalMascot::new(42);
        let out = m.step(MascotKind::Fox, 0.016, Some(zone()), [0.0; 4], None, false, SantaInput::default());
        assert!(out.draw.is_some());
        assert_eq!(out.draw.unwrap().0, MascotKind::Fox);

        // First click triggers celebratory dance
        let click = SantaInput { left_clicked: true, ..Default::default() };
        let out2 = m.step(MascotKind::Cat, 0.016, Some(zone()), [0.0; 4], Some((m.x, 100.0)), false, click);
        assert_eq!(out2.draw.unwrap().0, MascotKind::Cat);
        assert!(out2.lively);

        // Second quick click (<0.45s) triggers firework burst
        let out3 = m.step(MascotKind::Frog, 0.05, Some(zone()), [0.0; 4], Some((m.x, 100.0)), false, click);
        assert!(out3.firework.is_some());
    }
}

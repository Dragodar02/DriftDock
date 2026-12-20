//! Interactive seasonal pixel-art mascots for Autumn (Ginger Fox), Spring (Sakura Cat),
//! and Summer (Umbrella Frog) — rendered on the same GPU sprite pipeline as Santa.

use driftdock_ipc::MascotKind;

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
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SeasonalMascotOut {
    pub aura: Option<AuraDraw>,
    pub draw: Option<(MascotKind, SpriteDraw)>,
    pub firework: Option<(f32, f32)>,
    pub lively: bool,
    pub dirty: bool,
}

pub struct SeasonalMascot {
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
        if !matches!(kind, MascotKind::Fox | MascotKind::Cat | MascotKind::Frog) {
            return SeasonalMascotOut::default();
        }
        let Some(zone) = dock else {
            return SeasonalMascotOut::default();
        };
        let scale = self.tuning.scale.clamp(0.65, 1.50);
        let (min_x, max_x) = inset_span(zone.left, zone.right, 26.0 * scale + 10.0);
        if !self.initialized {
            self.x = (min_x + max_x) * 0.5;
            self.initialized = true;
        }
        self.x = self.x.clamp(min_x, max_x);

        let real_dt = dt.clamp(0.0, 0.05);
        let dt = real_dt * self.tuning.speed.clamp(0.5, 1.6);
        self.landing *= (-dt * 16.0).exp();
        self.anim += dt;
        self.mood_timer -= dt;
        self.last_click_ago = (self.last_click_ago + real_dt).min(9.0);
        self.scratch_energy = (self.scratch_energy - real_dt * 1.4).max(0.0);
        self.aura_burst = (self.aura_burst - dt * 0.85).max(0.0);

        let mut firework = None;

        // Use the glass edge profile, with hysteresis so a hovering
        // pointer cannot keep re-triggering jumps near the threshold.
        let (hover_lift, _) = dock_wave(self.x, dock_hover);
        if hover_lift < 4.0 {
            self.wave_armed = true;
        } else if hover_lift > 10.0 && self.wave_armed {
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
            if hit {
                if input.left_clicked {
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
                            if self.scratch_energy >= 2.2 {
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
            Mood::Rest | Mood::Jump | Mood::Petted => {}
        }

        if self.mood_timer <= 0.0 {
            let r = self.next_f32();
            if music_playing && r < 0.45 {
                self.mood = Mood::Dance;
                self.mood_timer = 2.8 + self.next_f32() * 2.4;
            } else if r < 0.65 {
                self.mood = Mood::Walk;
                self.mood_timer = 3.5 + self.next_f32() * 4.0;
                if self.next_f32() < 0.35 {
                    self.facing = -self.facing;
                }
            } else if r < 0.88 {
                self.mood = Mood::Rest;
                self.mood_timer = 2.2 + self.next_f32() * 2.8;
            } else {
                self.mood = Mood::Dance;
                self.mood_timer = 2.4 + self.next_f32() * 1.8;
            }
        }

        let frame = match self.mood {
            Mood::Walk => ((self.anim * 6.5) as u32) % 4,
            Mood::Rest => 1,
            Mood::Jump => if self.vy > 0.0 { 4 } else { 5 },
            Mood::Petted => 6,
            Mood::Dance => if ((self.anim * 5.0) as u32) % 2 == 0 { 7 } else { 4 },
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

        let aura = if self.tuning.magic_aura {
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
            draw: Some((kind, draw)),
            firework,
            lively: !matches!(self.mood, Mood::Rest) || self.y_off > 0.0 || aura.is_some(),
            dirty: true,
        }
    }
}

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

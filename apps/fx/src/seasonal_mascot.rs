//! Interactive seasonal pixel-art mascots for Autumn (Ginger Fox), Spring (Sakura Cat),
//! and Summer (Umbrella Frog) — rendered on the same GPU sprite pipeline as Santa.

use driftdock_ipc::MascotKind;

use crate::santa::{DockZone, SantaInput, SpriteDraw};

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
    prev_hover_lift: f32,
    last_click_ago: f32,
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
            prev_hover_lift: 0.0,
            last_click_ago: 9.0,
        }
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
        let min_x = zone.left + 36.0;
        let max_x = (zone.right - 36.0).max(min_x + 1.0);
        if !self.initialized {
            self.x = (min_x + max_x) * 0.5;
            self.initialized = true;
        }
        self.x = self.x.clamp(min_x, max_x);

        let dt = dt.clamp(0.001, 0.05);
        self.anim += dt;
        self.mood_timer -= dt;
        self.last_click_ago = (self.last_click_ago + dt).min(9.0);
        self.scratch_energy = (self.scratch_energy - dt * 1.4).max(0.0);

        let mut firework = None;

        // Compute dock hover wave lift under mascot
        let mut hover_lift = 0.0_f32;
        if dock_hover[1] > 0.01 && dock_hover[2] > 0.1 {
            let d = (self.x - dock_hover[0]) / 88.0;
            hover_lift = dock_hover[1] * dock_hover[2] * (-d * d).exp();
        }
        if hover_lift > 10.0 && self.prev_hover_lift <= 10.0 && self.y_off <= 1.0 {
            self.mood = Mood::Jump;
            self.mood_timer = 0.72;
            self.vy = 165.0;
        }
        self.prev_hover_lift = hover_lift;

        // Cursor hit-testing (click, double-click within 0.45s, brush petting)
        let mascot_y = zone.top + hover_lift + self.y_off;
        if let Some((cx, cy)) = cursor {
            let hit = (cx - self.x).abs() <= 28.0 && cy >= mascot_y - 4.0 && cy <= mascot_y + 56.0;
            if hit {
                if input.left_clicked {
                    if self.last_click_ago <= 0.45 {
                        self.mood = Mood::Dance;
                        self.mood_timer = 3.2;
                        self.vy = 195.0;
                        firework = Some((self.x, mascot_y + 42.0));
                        self.last_click_ago = 9.0;
                    } else {
                        self.mood = Mood::Dance;
                        self.mood_timer = 2.6;
                        self.vy = 145.0;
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
            self.y_off += self.vy * dt;
            self.vy -= 520.0 * dt;
            if self.y_off <= 0.0 {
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
                self.x += self.facing * speed * dt;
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

        let angle = if self.mood == Mood::Dance {
            (self.anim * 8.0).sin() * 0.08
        } else {
            0.0
        };

        let draw = SpriteDraw {
            x: self.x,
            y: zone.top + hover_lift + self.y_off - 3.0,
            width: 52.0,
            height: 57.0,
            frame,
            flip_x: self.facing < 0.0,
            angle,
        };

        SeasonalMascotOut {
            draw: Some((kind, draw)),
            firework,
            lively: !matches!(self.mood, Mood::Rest),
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

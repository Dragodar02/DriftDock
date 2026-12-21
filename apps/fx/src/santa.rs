//! High-craft pixel-art Santa mascot for Snowhush:
//! - 40x44 core Santa (16 frames): strolls/walks/dashes with snow footprints, wave-jumps off dock
//!   hover waves, 360 flips, and 6 classic dances (hopak, disco, handstand breakdance, dab, wiggle, wave).
//! - 64x44 wide Prop Scenes (40 frames): 11 everyday cozy/funny scenes + Headphones Music Vibe
//!   (reacts to Windows Media API!), Rare Firework & Sparkler Show, and Rare Parachute Gift Drop!
//! - 104x40 tandem Reindeer & Sleigh (8 frames) flying across the sky to top MuelleMenuBar & back.
//! - 144x46 crisp white speech bubbles (22 frames, bottom-tail & top-bar top-tail).
//! - Shuffle-bag rotation (no back-to-back repeats) + time-of-day cozy weighting + music reactivity.

use std::f32::consts::{PI, TAU};

pub const FRAME_W: u32 = 40;
pub const FRAME_H: u32 = 44;
pub const FRAME_COUNT: u32 = 16;
pub const ATLAS_W: u32 = FRAME_W * FRAME_COUNT;
pub const ATLAS_H: u32 = FRAME_H;
pub const ATLAS_RGBA: &[u8] = include_bytes!("santa_atlas.bin");

pub const SCENES_FRAME_W: u32 = 64;
pub const SCENES_FRAME_H: u32 = 44;
pub const SCENES_FRAME_COUNT: u32 = 44;
pub const SCENES_ATLAS_W: u32 = SCENES_FRAME_W * SCENES_FRAME_COUNT;
pub const SCENES_ATLAS_H: u32 = SCENES_FRAME_H;
pub const SCENES_ATLAS_RGBA: &[u8] = include_bytes!("scenes_atlas.bin");

pub const CD_GLYPH_W: u32 = 16;
pub const CD_GLYPH_H: u32 = 22;
pub const CD_GLYPH_COUNT: u32 = 16;
pub const CD_ATLAS_W: u32 = CD_GLYPH_W * CD_GLYPH_COUNT;
pub const CD_ATLAS_H: u32 = CD_GLYPH_H;
pub const CD_ATLAS_RGBA: &[u8] = include_bytes!("countdown_atlas.bin");

pub const SLEIGH_FRAME_W: u32 = 104;
pub const SLEIGH_FRAME_H: u32 = 40;
pub const SLEIGH_FRAME_COUNT: u32 = 8;
pub const SLEIGH_ATLAS_W: u32 = SLEIGH_FRAME_W * SLEIGH_FRAME_COUNT;
pub const SLEIGH_ATLAS_H: u32 = SLEIGH_FRAME_H;
pub const SLEIGH_ATLAS_RGBA: &[u8] = include_bytes!("sleigh_atlas.bin");

pub const SPEECH_FRAME_W: u32 = 104;
pub const SPEECH_FRAME_H: u32 = 32;
pub const SPEECH_FRAME_COUNT: u32 = 22;
pub const SPEECH_ATLAS_W: u32 = SPEECH_FRAME_W * SPEECH_FRAME_COUNT;
pub const SPEECH_ATLAS_H: u32 = SPEECH_FRAME_H;
pub const SPEECH_ATLAS_RGBA: &[u8] = include_bytes!("speech_atlas.bin");

const _: () = assert!(ATLAS_RGBA.len() == (ATLAS_W * ATLAS_H * 4) as usize);
const _: () = assert!(SCENES_ATLAS_RGBA.len() == (SCENES_ATLAS_W * SCENES_ATLAS_H * 4) as usize);
const _: () = assert!(SLEIGH_ATLAS_RGBA.len() == (SLEIGH_ATLAS_W * SLEIGH_ATLAS_H * 4) as usize);
const _: () = assert!(SPEECH_ATLAS_RGBA.len() == (SPEECH_ATLAS_W * SPEECH_ATLAS_H * 4) as usize);
const _: () = assert!(CD_ATLAS_RGBA.len() == (CD_ATLAS_W * CD_ATLAS_H * 4) as usize);

/// Pixel advance for each countdown glyph (`-1` = space, `0..9` digits, `10`='d', `11`='h', `12`='m', `13`='s', `14`=':', `15`=snowflake).
pub fn countdown_advance(glyph: i8) -> f32 {
    match glyph {
        -1 => 4.5,
        15 => 14.5,
        10 | 11 | 13 => 8.0,
        12 => 10.0,
        14 => 5.5,
        _ => 7.2,
    }
}

/// Formats a minimalist airy New Year countdown (`❄ 11d 23h`, `❄ 05h 42m`, `❄ 59m 12s`, or `❄ 2027` on Jan 1..7).
/// Returns `(glyph_codes, len)` where `len == 0` outside the winter holiday season (Dec 1 .. Jan 7).
pub fn format_ny_countdown(year: u32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> ([i8; 12], usize) {
    fn push(out: &mut [i8; 12], n: &mut usize, g: i8) {
        if *n < out.len() {
            out[*n] = g;
            *n += 1;
        }
    }
    fn push_2d(out: &mut [i8; 12], n: &mut usize, v: u32, pad: bool) {
        if pad || v >= 10 {
            push(out, n, ((v / 10) % 10) as i8);
        }
        push(out, n, (v % 10) as i8);
    }

    let mut out = [-1_i8; 12];
    let mut n = 0usize;

    if month == 1 && day <= 7 {
        // New Year celebration week: gleaming "❄ 2027"
        push(&mut out, &mut n, 15);
        push(&mut out, &mut n, -1);
        push(&mut out, &mut n, ((year / 1000) % 10) as i8);
        push(&mut out, &mut n, ((year / 100) % 10) as i8);
        push(&mut out, &mut n, ((year / 10) % 10) as i8);
        push(&mut out, &mut n, (year % 10) as i8);
        return (out, n);
    }
    if month != 12 {
        return (out, 0);
    }
    let secs_done = (day.saturating_sub(1)) * 86400 + hour * 3600 + minute * 60 + second;
    let total_dec: u32 = 31 * 86400;
    let rem = total_dec.saturating_sub(secs_done);
    let days = rem / 86400;
    let hrs = (rem % 86400) / 3600;
    let mins = (rem % 3600) / 60;
    let secs = rem % 60;

    push(&mut out, &mut n, 15);
    push(&mut out, &mut n, -1);
    if days > 0 {
        push_2d(&mut out, &mut n, days, false);
        push(&mut out, &mut n, 10);
        push(&mut out, &mut n, -1);
        push_2d(&mut out, &mut n, hrs, false);
        push(&mut out, &mut n, 11);
    } else if hrs > 0 {
        push_2d(&mut out, &mut n, hrs, false);
        push(&mut out, &mut n, 11);
        push(&mut out, &mut n, -1);
        push_2d(&mut out, &mut n, mins, true);
        push(&mut out, &mut n, 12);
    } else {
        push_2d(&mut out, &mut n, mins, true);
        push(&mut out, &mut n, 12);
        push(&mut out, &mut n, -1);
        push_2d(&mut out, &mut n, secs, true);
        push(&mut out, &mut n, 13);
    }
    (out, n)
}

const BASE_W: f32 = 80.0;
const BASE_H: f32 = 88.0;
const SCENES_W: f32 = 128.0;
const SCENES_H: f32 = 88.0;
const SLEIGH_W: f32 = 208.0;
const SLEIGH_H: f32 = 80.0;
const SPEECH_W: f32 = SPEECH_FRAME_W as f32;
const SPEECH_H: f32 = SPEECH_FRAME_H as f32;
const MARGIN: f32 = 76.0;
const STRIDE: f32 = 24.0;

// Core Santa frames (santa_atlas.bin)
const F_IDLE: u32 = 0;
const F_BLINK: u32 = 1;
const F_WALK1: u32 = 2;
const F_WALK2: u32 = 3;
const F_CROUCH: u32 = 4;
const F_JUMP: u32 = 5;
const F_HOPAK_L: u32 = 6;
const F_HOPAK_R: u32 = 7;
const F_DISCO_L: u32 = 8;
const F_DISCO_R: u32 = 9;
const F_WAVE: u32 = 10;
const F_WIGGLE: u32 = 11;
const F_BREAK_L: u32 = 12;
const F_BREAK_R: u32 = 13;
const F_DAB: u32 = 14;
const F_SURF: u32 = 15;

// Wide Prop Scene frames (scenes_atlas.bin)
const SC_COOKIE_HOLD: u32 = 0;
const SC_COOKIE_BITE: u32 = 1;
const SC_COOKIE_MUNCH: u32 = 2;
const SC_MILK_HOLD: u32 = 3;
const SC_MILK_CHUG: u32 = 4;
const SC_MILK_DONE: u32 = 5;
const SC_BED_SLEEP0: u32 = 6;
const SC_BED_SLEEP1: u32 = 7;
const SC_BED_WAKE: u32 = 8;
const SC_SCROLL_READ: u32 = 9;
const SC_SCROLL_THINK: u32 = 10;
const SC_SCROLL_NICE: u32 = 11;
const SC_FIRE_0: u32 = 12;
const SC_SNOW_SCOOP: u32 = 15;
const SC_SNOW_WIND: u32 = 16;
const SC_SNOW_THROW: u32 = 17;
const SC_GAMER_0: u32 = 18;
const SC_GAMER_1: u32 = 19;
const SC_GAMER_BUSTED: u32 = 20;
const SC_GUITAR_0: u32 = 21;
const SC_JUGGLE_0: u32 = 24;
const SC_JUGGLE_1: u32 = 25;
const SC_JUGGLE_BONK: u32 = 26;
const SC_ANGEL_0: u32 = 27;
const SC_ANGEL_1: u32 = 28;
const SC_FACEPLANT: u32 = 29;
const SC_FISH_WAIT: u32 = 30;
const SC_FISH_BITE: u32 = 31;
const SC_FISH_GIFT: u32 = 32;
const SC_FISH_BOOT: u32 = 33;
const SC_HEADPHONES_0: u32 = 34;
const SC_HEADPHONES_1: u32 = 35;
const SC_FIREWORK_LIGHT: u32 = 36;
const SC_FIREWORK_SPARK: u32 = 37;
const SC_PARACHUTE: u32 = 38;
const SC_CATCH_GIFT: u32 = 39;
const SC_BUILD_SNOWMAN: u32 = 40;
const SC_BUDDY_IDLE: u32 = 41;
const SC_BUDDY_WAVE: u32 = 42;
const SC_SANTA_SURPRISED: u32 = 43;

// Reindeer & sleigh frames (sleigh_atlas.bin)
const SF_EMPTY_G0: u32 = 0;
const SF_SANTA_G0: u32 = 3;
const SF_EMPTY_STAND: u32 = 6;
const SF_SANTA_STAND: u32 = 7;

// Speech bubble frames (speech_atlas.bin)
const SP_HOHO: u32 = 0;
const SP_HOHO_BOLD: u32 = 1;
const SP_WHEEE: u32 = 2;
const SP_LETS_GO: u32 = 3;
const SP_XMAS: u32 = 4;
const SP_DANCE: u32 = 5;
const SP_BRRR: u32 = 6;
const SP_YEEHAW: u32 = 7;
const SP_TOP_HOHO: u32 = 8;
const SP_TOP_HOHO_BOLD: u32 = 9;
const SP_TOP_DANCE: u32 = 10;
const SP_TOP_LETS_GO: u32 = 11;
const SP_OM_NOM: u32 = 12;
const SP_AHHH: u32 = 13;
const SP_ZZZ: u32 = 14;
const SP_NICE: u32 = 15;
const SP_COZY: u32 = 16;
const SP_GG: u32 = 17;
const SP_ROCK_ON: u32 = 18;
const SP_OOPS: u32 = 19;
const SP_VIBE: u32 = 20;
const SP_BOOM: u32 = 21;

#[derive(Clone, Copy, Debug)]
pub struct SpriteDraw {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub angle: f32,
    pub frame: u32,
    pub flip_x: bool,
}

/// Twinkling holiday stars and gentle frosted halo drawn behind any mascot.
#[derive(Clone, Copy, Debug)]
pub struct AuraDraw {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub intensity: f32,
    pub burst: f32,
    pub seed: f32,
    pub palette: u8,
}

/// Live customizable mascot tuning synced from `DriftDockSettings::mascot_config`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MascotTuning {
    pub scale: f32,
    pub speed: f32,
    pub magic_aura: bool,
    pub aura_palette: u8,
    pub speech_bubbles: bool,
    pub snowball_roll: bool,
    pub sleigh_flights: bool,
}

impl Default for MascotTuning {
    fn default() -> Self {
        Self {
            scale: 1.0,
            speed: 1.0,
            magic_aura: true,
            aura_palette: 0,
            speech_bubbles: true,
            snowball_roll: true,
            sleigh_flights: true,
        }
    }
}

/// Giant rolling packed snowball containing Santa as he gathers dock snow before popping!
#[derive(Clone, Copy, Debug)]
pub struct SnowballDraw {
    pub x: f32,
    pub y: f32,
    pub diameter: f32,
    pub opacity: f32,
    pub roll_angle: f32,
    pub crack: f32,
    pub growth: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SantaInput {
    /// True on the frame the user left-clicks (edge-triggered, no global mouse hook).
    pub left_clicked: bool,
    /// True on the frame the user triggers a snowball throw (Alt+Click anywhere, or Ctrl+Click on desktop/dock).
    pub throw_snowball: bool,
}

#[derive(Clone, Copy, Debug)]
struct IncomingSnowball {
    elapsed: f32,
    impact_time: f32,
    origin_x: f32,
    origin_y: f32,
    will_dodge: bool,
    reacted: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct DockZone {
    pub left: f32,
    pub right: f32,
    pub top: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct MenuBarZone {
    pub left: f32,
    pub right: f32,
    pub bottom_y: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SantaEvents {
    pub dirty: bool,
    pub lively: bool,
    pub ground_x: Option<f32>,
    pub steps: [(f32, f32); 4],
    pub step_count: usize,
    pub splash: Option<(f32, f32)>,
    /// Shimmering snow stardust emitted behind the flying reindeer sleigh: (x, y, force).
    pub trail: Option<(f32, f32, f32)>,
    /// Real physical snowball thrown by Santa: (x, y, vx, vy).
    pub snowball: Option<(f32, f32, f32, f32)>,
    /// Real Snowhush firework rocket launched straight up from Santa: (x, y).
    pub firework: Option<(f32, f32)>,
    /// Live golden sparkler sparks right at Santa's hand: (x, y).
    pub sparkler: Option<(f32, f32)>,
    /// Rolling giant snowball scoops settled dock snow: (center_x, radius).
    pub scoop: Option<(f32, f32)>,
    /// Giant snowball pops into an explosive fountain of snow lumps & powder: (x, y, radius).
    pub snowball_pop: Option<(f32, f32, f32)>,
}

impl SantaEvents {
    fn push_step(&mut self, x: f32, meta: f32) {
        if self.step_count < self.steps.len() {
            self.steps[self.step_count] = (x, meta);
            self.step_count += 1;
        }
    }

    pub fn steps(&self) -> &[(f32, f32)] {
        &self.steps[..self.step_count]
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SantaOutput {
    pub aura: Option<AuraDraw>,
    pub santa: Option<SpriteDraw>,
    pub scene: Option<SpriteDraw>,
    /// Giant rolling snowball drawn in place of Santa while he rolls & collects dock snow.
    pub snowball: Option<SnowballDraw>,
    /// Standalone mini-snowman buddy built by Santa on the dock!
    pub buddy: Option<SpriteDraw>,
    /// Extra wide prop drawn from scenes_atlas (e.g. descending parachute gift during rare event).
    pub prop: Option<SpriteDraw>,
    pub sleigh: Option<SpriteDraw>,
    pub speech: Option<SpriteDraw>,
    pub events: SantaEvents,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WalkGait {
    Stroll,
    Brisk,
    Dash,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MoveKind {
    Hopak,
    Disco,
    Breakdance,
    Dab,
    FlipJump,
    Wiggle,
    Wave,
    Cookie,
    Milk,
    BedNap,
    Scroll,
    Campfire,
    Snowball,
    Gamer,
    Guitar,
    Juggle,
    SnowAngel,
    Fishing,
    MusicVibe,
    BuildSnowman,
    SnowballRoll,
}

const DOCK_MOVES: [MoveKind; 21] = [
    MoveKind::Cookie,
    MoveKind::Milk,
    MoveKind::BedNap,
    MoveKind::Scroll,
    MoveKind::Campfire,
    MoveKind::Snowball,
    MoveKind::Gamer,
    MoveKind::Guitar,
    MoveKind::Juggle,
    MoveKind::SnowAngel,
    MoveKind::Fishing,
    MoveKind::MusicVibe,
    MoveKind::BuildSnowman,
    MoveKind::SnowballRoll,
    MoveKind::Hopak,
    MoveKind::Disco,
    MoveKind::Breakdance,
    MoveKind::Dab,
    MoveKind::FlipJump,
    MoveKind::Wiggle,
    MoveKind::Wave,
];

const BAR_MOVES: [MoveKind; 7] = [
    MoveKind::Hopak,
    MoveKind::Disco,
    MoveKind::Breakdance,
    MoveKind::Dab,
    MoveKind::FlipJump,
    MoveKind::Wiggle,
    MoveKind::Wave,
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    Idle { elapsed: f32, duration: f32 },
    Walk { target: f32, speed: f32, phase: f32, gait: WalkGait },
    Jump { elapsed: f32, crouch: f32, air: f32, land: f32, height: f32, vx: f32, flip: bool, wave: bool, landed: bool },
    Hopak { elapsed: f32, duration: f32, last_beat: i32 },
    Disco { elapsed: f32, duration: f32, last_beat: i32 },
    Breakdance { elapsed: f32, duration: f32, last_beat: i32, popped: bool },
    Dab { elapsed: f32, duration: f32, flipped_mid: bool },
    Wiggle { elapsed: f32, duration: f32, last_beat: i32 },
    Wave { elapsed: f32, duration: f32 },
    // 12 Everyday Prop Scenes + Rare Firework Show (rendered via scenes_atlas.bin)
    Cookie { elapsed: f32, duration: f32, said: bool },
    Milk { elapsed: f32, duration: f32, said: bool },
    BedNap { elapsed: f32, duration: f32, startled: bool, spawned: bool, said: bool },
    Scroll { elapsed: f32, duration: f32, said: bool },
    Campfire { elapsed: f32, duration: f32, said: bool },
    Snowball { elapsed: f32, duration: f32, thrown: bool, target_x: f32, target_y: f32 },
    Gamer { elapsed: f32, duration: f32, busted: bool, said: bool },
    Guitar { elapsed: f32, duration: f32, last_beat: i32, said: bool },
    Juggle { elapsed: f32, duration: f32, will_bonk: bool, bonked: bool },
    SnowAngel { elapsed: f32, duration: f32, faceplant: bool, splashed: bool, said: bool },
    Fishing { elapsed: f32, duration: f32, jackpot: bool, caught_said: bool },
    MusicVibe { elapsed: f32, duration: f32, last_beat: i32, said: bool },
    Firework { elapsed: f32, duration: f32, rockets_fired: u32, said: bool },
    CatchCelebrate { elapsed: f32, duration: f32 },
    BuildSnowman { elapsed: f32, duration: f32, spawned: bool },
    Surprised { elapsed: f32, duration: f32 },
    /// Turbo sprint -> transforms into a growing rolling snowball that gathers dock snow -> pops into flying snow!
    SnowballRoll {
        /// 0 = turbo sprint acceleration, 1 = rolling & gathering snow, 2 = pre-pop swell & crack, 3 = popped pop-out landing
        stage: u8,
        elapsed: f32,
        speed: f32,
        phase: f32,
        radius: f32,
        roll_angle: f32,
        roll_dur: f32,
        said_go: bool,
        popped: bool,
    },
}

#[derive(Clone, Copy, Debug)]
struct BuddySnowman {
    x: f32,
    age: f32,
    life: f32,
    wave_timer: f32,
    waving: f32,
}

#[derive(Clone, Copy, Debug)]
struct Speech {
    elapsed: f32,
    duration: f32,
    frame: u32,
    top_bar: bool,
}

#[derive(Clone, Copy, Debug)]
struct ExitSleigh {
    elapsed: f32,
    dur: f32,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    scale: f32,
}

/// Rare "wow" event: sleigh flies overhead and drops a golden gift on a parachute for Santa to run & catch!
#[derive(Clone, Copy, Debug)]
struct ParachuteEvent {
    sleigh_t: f32,
    sleigh_dur: f32,
    sleigh_dir: f32,
    sleigh_y: f32,
    drop_x: f32,
    dropped: bool,
    gift_y: f32,
    gift_vy: f32,
    sway_t: f32,
}

#[derive(Clone, Copy, Debug)]
enum Journey {
    OnDock { stay: f32, next_trip: f32 },
    CallSleighUp { elapsed: f32 },
    SleighArriveDock { elapsed: f32, dur: f32, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), dir: f32 },
    BoardDock { elapsed: f32, dur: f32, sleigh_x: f32, dir: f32, start_x: f32 },
    ReadyTakeoffDock { elapsed: f32, sleigh_x: f32, dir: f32 },
    FlyToBar { elapsed: f32, dur: f32, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), target_x: f32 },
    AlightBar { elapsed: f32, dur: f32, sleigh_x: f32, dir: f32, land_x: f32 },
    OnBar { stay: f32, stay_dur: f32, pokes: u32 },
    CallSleighDown { elapsed: f32 },
    SleighArriveBar { elapsed: f32, dur: f32, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), dir: f32 },
    BoardBar { elapsed: f32, dur: f32, sleigh_x: f32, dir: f32, start_x: f32 },
    FlyToDock { elapsed: f32, dur: f32, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), target_x: f32 },
    AlightDock { elapsed: f32, dur: f32, sleigh_x: f32, dir: f32, land_x: f32 },
}

pub struct Santa {
    pub x: f32,
    pub dir: f32,
    action: Action,
    journey: Journey,
    exit_sleigh: Option<ExitSleigh>,
    parachute: Option<ParachuteEvent>,
    buddy: Option<BuddySnowman>,
    ny_barrage_left: u32,
    ny_barrage_timer: f32,
    ny_celebrated: bool,
    rare_timer: f32,
    next_rare_is_parachute: bool,
    speech: Option<Speech>,
    speech_cooldown: f32,
    dock_bag: Vec<MoveKind>,
    bar_bag: Vec<MoveKind>,
    last_move: Option<MoveKind>,
    disabled_moves:u32,
    was_music_playing: bool,
    music_react_cooldown: f32,
    last_step_x: f32,
    next_left: bool,
    blink_timer: f32,
    startle_cooldown: f32,
    wave_cooldown: f32,
    prev_arch_lift: f32,
    trail_acc: f32,
    rng: u64,
    initialized: bool,
    first_show_done: bool,
    clock_s: f32,
    last_click_at: f32,
    click_cycle: u32,
    dbl_click_next_sleigh: bool,
    pet_prev_x: f32,
    pet_dir: f32,
    pet_flips: u32,
    pet_timer: f32,
    pet_cooldown: f32,
    snowball_cooldown: f32,
    interaction_boost: f32,
    incoming: Option<IncomingSnowball>,
    pending_revenge: Option<(f32, f32, f32)>,
    star_timer: f32,
    star_active: f32,
    star_intensity: f32,
    star_burst: f32,
    star_seed: f32,
    tuning: MascotTuning,
}

fn cubic(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> ((f32, f32), (f32, f32)) {
    let u = 1.0 - t;
    let uu = u * u;
    let tt = t * t;
    let x = uu * u * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + tt * t * p3.0;
    let y = uu * u * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + tt * t * p3.1;
    let dx = 3.0 * uu * (p1.0 - p0.0) + 6.0 * u * t * (p2.0 - p1.0) + 3.0 * tt * (p3.0 - p2.0);
    let dy = 3.0 * uu * (p1.1 - p0.1) + 6.0 * u * t * (p2.1 - p1.1) + 3.0 * tt * (p3.1 - p2.1);
    ((x, y), (dx, dy))
}

fn smoothstep01(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Match the smooth bell in pileFragment so all characters ride the same
/// magnification wave as the glass ledge. Returns height and local slope.
pub(crate) fn dock_wave(x: f32, [center, amount, lift, radius]: [f32; 4]) -> (f32, f32) {
    if amount <= 0.001 || radius <= 1.0 {
        return (0.0, 0.0);
    }
    let dx = x - center;
    let t = (1.0 - dx.abs() / radius).clamp(0.0, 1.0);
    let amplitude = amount * lift;
    (smoothstep01(t) * amplitude, -dx.signum() * 6.0 * t * (1.0 - t) * amplitude / radius)
}

/// Very short docks have no runway. Collapse to the center instead of
/// passing inverted bounds to clamp when the dock shrinks mid-action.
pub(crate) fn inset_span(left: f32, right: f32, margin: f32) -> (f32, f32) {
    if right - left <= 2.0 * margin {
        let center = (left + right) * 0.5;
        (center, center)
    } else {
        (left + margin, right - margin)
    }
}

impl Santa {
    pub fn new(seed: u64) -> Self {
        Self {
            x: 0.0,
            dir: 1.0,
            action: Action::Idle { elapsed: 0.0, duration: 1.4 },
            // Relaxed natural rhythm: live calmly on the dock first, fly on reindeer much less frequently!
            journey: Journey::OnDock { stay: 0.0, next_trip: 95.0 },
            exit_sleigh: None,
            parachute: None,
            buddy: None,
            ny_barrage_left: 0,
            ny_barrage_timer: 0.0,
            ny_celebrated: false,
            // First rare "wow" event (Parachute Gift or Firework Show) ~80 s in, then every 5-8 minutes!
            rare_timer: 80.0,
            next_rare_is_parachute: true,
            speech: None,
            speech_cooldown: 3.0,
            dock_bag: Vec::with_capacity(32),
            bar_bag: Vec::with_capacity(8),
            last_move: None,
            disabled_moves:0,
            was_music_playing: false,
            music_react_cooldown: 0.0,
            last_step_x: 0.0,
            next_left: true,
            blink_timer: 2.2,
            startle_cooldown: 0.0,
            wave_cooldown: 0.0,
            prev_arch_lift: 0.0,
            trail_acc: 0.0,
            rng: seed.wrapping_add(0x9E37_79B9_7F4A_7C15) | 1,
            initialized: false,
            first_show_done: false,
            clock_s: 0.0,
            last_click_at: -10.0,
            click_cycle: 0,
            dbl_click_next_sleigh: false,
            pet_prev_x: 0.0,
            pet_dir: 0.0,
            pet_flips: 0,
            pet_timer: 0.0,
            pet_cooldown: 0.0,
            snowball_cooldown: 0.0,
            interaction_boost: 0.0,
            incoming: None,
            pending_revenge: None,
            star_timer: 4.5,
            star_active: 0.0,
            star_intensity: 0.0,
            star_burst: 0.0,
            star_seed: ((seed & 0xFF) as f32) * 0.13 + 1.0,
            tuning: MascotTuning::default(),
        }
    }

    pub fn configure_moves(&mut self, disabled:u32, preview:Option<usize>, width:f32, height:f32) {
        if self.disabled_moves!=disabled {
            self.disabled_moves=disabled;
            self.bar_bag.clear();
            self.dock_bag.clear();
            if disabled!=0 {
                self.journey=Journey::OnDock{stay:0.,next_trip:180.};
                self.action=Action::Idle{elapsed:0.,duration:1.};
                self.first_show_done=true;
            }
        }
        if let Some(i)=preview.filter(|&i|i<DOCK_MOVES.len() && disabled&(1<<i)==0){
            self.journey=Journey::OnDock{stay:0.,next_trip:180.};
            self.first_show_done=true;
            self.action=self.build_action(DOCK_MOVES[i],false,None,width,height);
        }
    }

    pub fn set_tuning(&mut self, tuning: MascotTuning) {
        self.tuning = tuning;
    }

    fn next_u32(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        (x >> 32) as u32
    }

    fn next_f32(&mut self) -> f32 {
        (self.next_u32() & 0x00FF_FFFF) as f32 / 16_777_216.0
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next_f32()
    }

    fn shuffle(&mut self, slice: &mut [MoveKind]) {
        for i in (1..slice.len()).rev() {
            let j = (self.next_u32() as usize) % (i + 1);
            slice.swap(i, j);
        }
    }

    /// Shuffle-bag draw: cycles cleanly through all 19 moves without immediate repeats.
    /// - When music is playing (Windows Media API): boosts headphones, guitar, disco, hopak, breakdance!
    /// - When quiet at night (22:00..06:00): boosts cozy scenes (bed nap, campfire, milk, cookie)!
    fn draw_move(&mut self, mini: bool, local_hour: u32, music_playing: bool) -> MoveKind {
        let bag = if mini { &mut self.bar_bag } else { &mut self.dock_bag };
        if bag.is_empty() {
            if mini {
                bag.extend_from_slice(&BAR_MOVES);
                if music_playing {
                    bag.extend_from_slice(&[MoveKind::Disco, MoveKind::Hopak, MoveKind::Breakdance]);
                }
            } else {
                bag.extend_from_slice(&DOCK_MOVES);
                if music_playing {
                    bag.extend_from_slice(&[
                        MoveKind::MusicVibe,
                        MoveKind::MusicVibe,
                        MoveKind::Guitar,
                        MoveKind::Disco,
                        MoveKind::Hopak,
                        MoveKind::Breakdance,
                    ]);
                } else if local_hour >= 22 || local_hour < 6 {
                    bag.extend_from_slice(&[MoveKind::BedNap, MoveKind::Campfire, MoveKind::Milk, MoveKind::Cookie]);
                }
            }
            if self.disabled_moves!=0 {
                bag.retain(|m|DOCK_MOVES.iter().position(|v|v==m).is_some_and(|i|self.disabled_moves&(1<<i)==0));
            }
            let mut tmp = std::mem::take(bag);
            self.shuffle(&mut tmp);
            if let Some(prev) = self.last_move
                && tmp.last() == Some(&prev)
                && tmp.len() > 1
            {
                let swap_idx = tmp.len() - 2;
                let last_idx = tmp.len() - 1;
                tmp.swap(swap_idx, last_idx);
            }
            if mini {
                self.bar_bag = tmp;
            } else {
                self.dock_bag = tmp;
            }
        }
        let chosen = if mini { self.bar_bag.pop() } else { self.dock_bag.pop() }.unwrap_or(MoveKind::Hopak);
        self.last_move = Some(chosen);
        chosen
    }

    fn say(&mut self, frame: u32, duration: f32, top_bar: bool, force: bool) {
        if !self.tuning.speech_bubbles {
            return;
        }
        if !force && (self.speech.is_some() || self.speech_cooldown > 0.0) {
            return;
        }
        self.speech = Some(Speech { elapsed: 0.0, duration, frame, top_bar });
        self.speech_cooldown = self.range(14.0, 26.0);
    }

    fn say_random_chill(&mut self, mini: bool) {
        let r = self.next_f32();
        if mini {
            let fr = if r < 0.65 { SP_TOP_HOHO } else { SP_TOP_HOHO_BOLD };
            let dur = self.range(2.4, 3.2);
            self.say(fr, dur, true, false);
        } else {
            let fr = if r < 0.60 {
                SP_HOHO
            } else if r < 0.80 {
                SP_XMAS
            } else {
                SP_BRRR
            };
            let dur = self.range(2.5, 3.4);
            self.say(fr, dur, false, false);
        }
    }

    fn say_for_dance(&mut self, mini: bool) {
        if self.speech.is_some() || self.speech_cooldown > 0.0 || self.next_f32() > 0.55 {
            return;
        }
        let r = self.next_f32();
        if mini {
            let fr = if r < 0.50 {
                SP_TOP_HOHO
            } else if r < 0.80 {
                SP_TOP_DANCE
            } else {
                SP_TOP_HOHO_BOLD
            };
            let dur = self.range(2.4, 3.0);
            self.say(fr, dur, true, false);
        } else {
            let fr = if r < 0.45 {
                SP_HOHO
            } else if r < 0.75 {
                SP_DANCE
            } else if r < 0.90 {
                SP_XMAS
            } else {
                SP_BRRR
            };
            let dur = self.range(2.5, 3.2);
            self.say(fr, dur, false, false);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn step_speech(
        &mut self,
        dt: f32,
        view_w: f32,
        view_h: f32,
        bar_bottom_y: f32,
        santa_draw: Option<SpriteDraw>,
        scene_draw: Option<SpriteDraw>,
        sleigh_draw: Option<SpriteDraw>,
        ev: &mut SantaEvents,
    ) -> Option<SpriteDraw> {
        let mut sp = self.speech?;
        sp.elapsed += dt;
        if sp.elapsed >= sp.duration {
            self.speech = None;
            ev.dirty = true;
            return None;
        }
        self.speech = Some(sp);

        let pop_in = 0.16;
        let pop_out = 0.22;
        let (scale, lift) = if sp.elapsed < pop_in {
            let u = sp.elapsed / pop_in;
            let s = if u < 0.7 { 0.25 + (u / 0.7) * 0.83 } else { 1.08 - ((u - 0.7) / 0.3) * 0.08 };
            (s, (1.0 - u) * -4.0)
        } else if sp.elapsed > sp.duration - pop_out {
            let u = (sp.elapsed - (sp.duration - pop_out)) / pop_out;
            let s = (1.0 - u * 0.82).max(0.15);
            (s, u * if sp.top_bar { -5.0 } else { 7.0 })
        } else {
            let bob = ((sp.elapsed - pop_in) * 4.4).sin() * 2.0;
            (1.0, bob)
        };
        let angle = if (scale - 1.0).abs() < 0.01 { (sp.elapsed * 3.4).sin() * 0.022 } else { 0.0 };

        let (ax, ay) = if sp.top_bar {
            let s = santa_draw?;
            let x = (s.x + 9.0).clamp(52.0, view_w - 52.0);
            let y = bar_bottom_y - SPEECH_H * scale - 1.0 + lift;
            (x, y)
        } else if let Some(s) = santa_draw.or(scene_draw) {
            let low_y = matches!(self.action, Action::BedNap { startled: false, .. } | Action::SnowAngel { .. });
            let head_h = if low_y { s.height * 0.66 } else { s.height - 2.0 };
            let x = (s.x + 13.0).clamp(60.0, view_w - 60.0);
            let y = (s.y + head_h + lift).min(view_h - SPEECH_H - 6.0);
            (x, y)
        } else if let Action::SnowballRoll { radius, .. } = self.action {
            let x = (self.x + 13.0).clamp(60.0, view_w - 60.0);
            let y = (70.0 + radius * 2.0 + 6.0 + lift).min(view_h - SPEECH_H - 6.0);
            (x, y)
        } else if let Some(sl) = sleigh_draw {
            let sl_dir = if sl.flip_x { -1.0 } else { 1.0 };
            let sl_scale = sl.width / SLEIGH_W;
            let seat_x = sl.x - sl_dir * 52.0 * sl_scale;
            let x = (seat_x + 13.0).clamp(60.0, view_w - 60.0);
            let y = (sl.y + sl.height - 4.0 + lift).min(view_h - SPEECH_H - 6.0);
            (x, y)
        } else {
            return None;
        };

        ev.dirty = true;
        if sp.elapsed < pop_in || sp.elapsed > sp.duration - pop_out {
            ev.lively = true;
        }
        Some(SpriteDraw {
            x: ax,
            y: ay,
            width: SPEECH_W * scale,
            height: SPEECH_H * scale,
            angle,
            frame: sp.frame,
            flip_x: false,
        })
    }

    fn build_action(&mut self, kind: MoveKind, mini: bool, cursor: Option<(f32, f32)>, view_w: f32, view_h: f32) -> Action {
        let jump_scale = if mini { 0.38 } else { 1.0 };
        match kind {
            MoveKind::Hopak => Action::Hopak { elapsed: 0.0, duration: self.range(4.5, 6.8), last_beat: -1 },
            MoveKind::Disco => Action::Disco { elapsed: 0.0, duration: self.range(4.5, 6.8), last_beat: -1 },
            MoveKind::Breakdance => Action::Breakdance { elapsed: 0.0, duration: self.range(4.0, 5.8), last_beat: -1, popped: false },
            MoveKind::Dab => Action::Dab { elapsed: 0.0, duration: 2.6, flipped_mid: false },
            MoveKind::FlipJump => Action::Jump {
                elapsed: 0.0,
                crouch: 0.14,
                air: if mini { 0.50 } else { 0.68 },
                land: 0.18,
                height: self.range(56.0, 72.0) * jump_scale,
                vx: 0.0,
                flip: !mini || self.next_f32() < 0.4,
                wave: false,
                landed: false,
            },
            MoveKind::Wiggle => Action::Wiggle { elapsed: 0.0, duration: self.range(3.5, 5.2), last_beat: -1 },
            MoveKind::Wave => Action::Wave { elapsed: 0.0, duration: self.range(2.6, 3.8) },
            // Unhurried, natural pose durations for all 12 everyday prop scenes!
            MoveKind::Cookie => Action::Cookie { elapsed: 0.0, duration: self.range(6.5, 9.0), said: false },
            MoveKind::Milk => Action::Milk { elapsed: 0.0, duration: self.range(6.0, 8.5), said: false },
            MoveKind::BedNap => Action::BedNap { elapsed: 0.0, duration: self.range(10.5, 16.0), startled: false, spawned: false, said: false },
            MoveKind::Scroll => Action::Scroll { elapsed: 0.0, duration: self.range(6.5, 9.5), said: false },
            MoveKind::Campfire => Action::Campfire { elapsed: 0.0, duration: self.range(9.5, 14.0), said: false },
            MoveKind::Snowball => {
                let (tx, ty) = cursor
                    .filter(|&(cx, cy)| cx > 40.0 && cx < view_w - 40.0 && cy > 140.0 && cy < view_h - 40.0)
                    .unwrap_or_else(|| {
                        let ox = self.range(-420.0, 420.0);
                        ((self.x + if ox.abs() < 120.0 { 260.0 * self.dir } else { ox }).clamp(120.0, view_w - 120.0), self.range(460.0, 880.0))
                    });
                self.dir = if tx >= self.x { 1.0 } else { -1.0 };
                Action::Snowball { elapsed: 0.0, duration: 3.1, thrown: false, target_x: tx, target_y: ty }
            }
            MoveKind::Gamer => Action::Gamer { elapsed: 0.0, duration: self.range(8.5, 12.5), busted: false, said: false },
            MoveKind::Guitar => Action::Guitar { elapsed: 0.0, duration: self.range(6.0, 8.8), last_beat: -1, said: false },
            MoveKind::Juggle => Action::Juggle { elapsed: 0.0, duration: self.range(6.5, 8.8), will_bonk: self.next_f32() < 0.62, bonked: false },
            MoveKind::SnowAngel => Action::SnowAngel {
                elapsed: 0.0,
                duration: self.range(6.0, 8.5),
                faceplant: self.next_f32() < 0.45,
                splashed: false,
                said: false,
            },
            MoveKind::Fishing => Action::Fishing {
                elapsed: 0.0,
                duration: self.range(8.5, 11.5),
                jackpot: self.next_f32() < 0.55,
                caught_said: false,
            },
            MoveKind::MusicVibe => Action::MusicVibe { elapsed: 0.0, duration: self.range(7.5, 11.5), last_beat: -1, said: false },
            MoveKind::BuildSnowman => {
                if self.buddy.is_some() {
                    // Already has a snowman buddy standing on the dock — wave happily instead!
                    Action::Wave { elapsed: 0.0, duration: self.range(2.6, 3.6) }
                } else {
                    Action::BuildSnowman { elapsed: 0.0, duration: self.range(4.2, 5.2), spawned: false }
                }
            }
            MoveKind::SnowballRoll => {
                if self.tuning.snowball_roll {
                    self.start_snowball_roll(0, 155.0)
                } else {
                    Action::Hopak { elapsed: 0.0, duration: self.range(4.2, 6.0), last_beat: -1 }
                }
            }
        }
    }

    fn start_snowball_roll(&mut self, initial_stage: u8, initial_speed: f32) -> Action {
        Action::SnowballRoll {
            stage: initial_stage,
            elapsed: 0.0,
            speed: initial_speed,
            phase: 0.0,
            radius: 26.0,
            roll_angle: 0.0,
            roll_dur: self.range(2.2, 3.1),
            said_go: false,
            popped: false,
        }
    }

    fn pick_walk(&mut self, min_x: f32, max_x: f32, mini: bool) -> Action {
        let span = max_x - min_x;
        let mut target = self.range(min_x, max_x);
        let min_move = if mini { 70.0 } else { 150.0 };
        if (target - self.x).abs() < min_move {
            target = if self.x - min_x > max_x - self.x {
                (self.x - self.range(min_move, (span * 0.55).max(min_move + 20.0))).max(min_x)
            } else {
                (self.x + self.range(min_move, (span * 0.55).max(min_move + 20.0))).min(max_x)
            };
        }
        self.dir = if target >= self.x { 1.0 } else { -1.0 };
        let dist = (target - self.x).abs();
        let r = self.next_f32();
        let (gait, speed) = if mini {
            if r < 0.45 {
                (WalkGait::Stroll, self.range(28.0, 40.0))
            } else if r < 0.85 {
                (WalkGait::Brisk, self.range(52.0, 74.0))
            } else {
                (WalkGait::Dash, self.range(92.0, 118.0))
            }
        } else if dist > 480.0 && r > 0.62 {
            // Energetic sprint across the dock!
            (WalkGait::Dash, self.range(140.0, 178.0))
        } else if r < 0.42 {
            // Calm leisurely winter stroll
            (WalkGait::Stroll, self.range(34.0, 50.0))
        } else if r < 0.82 {
            // Normal cheerful walk
            (WalkGait::Brisk, self.range(70.0, 98.0))
        } else {
            // Peppy quick jog!
            (WalkGait::Dash, self.range(138.0, 172.0))
        };
        Action::Walk { target, speed, phase: 0.0, gait }
    }

    #[allow(clippy::too_many_arguments)]
    fn pick_next(
        &mut self,
        min_x: f32,
        max_x: f32,
        just_walked: bool,
        mini: bool,
        local_hour: u32,
        music_playing: bool,
        cursor: Option<(f32, f32)>,
        view_w: f32,
        view_h: f32,
    ) {
        if self.disabled_moves!=0 && !DOCK_MOVES.iter().enumerate().any(|(i,m)| self.disabled_moves&(1<<i)==0 && (!mini||BAR_MOVES.contains(m))) {
            self.action=Action::Idle{elapsed:0.,duration:3.};
            return;
        }
        if !self.first_show_done {
            self.first_show_done = true;
            let starter = if music_playing && !mini {
                MoveKind::MusicVibe
            } else if !mini {
                MoveKind::Cookie
            } else {
                MoveKind::Hopak
            };
            self.last_move = Some(starter);
            self.action = self.build_action(starter, mini, cursor, view_w, view_h);
            return;
        }
        let r = self.next_f32();
        let min_span = if mini { 80.0 } else { 180.0 };
        if just_walked {
            if r < 0.22 {
                self.action = Action::Idle { elapsed: 0.0, duration: self.range(2.6, 5.4) };
            } else {
                let kind = self.draw_move(mini, local_hour, music_playing);
                self.action = self.build_action(kind, mini, cursor, view_w, view_h);
                if matches!(kind, MoveKind::Hopak | MoveKind::Disco | MoveKind::Breakdance | MoveKind::Dab | MoveKind::Wiggle | MoveKind::Wave) {
                    self.say_for_dance(mini);
                }
            }
        } else if r < 0.56 && max_x - min_x > min_span {
            self.action = self.pick_walk(min_x, max_x, mini);
        } else if r < 0.74 {
            self.action = Action::Idle { elapsed: 0.0, duration: self.range(2.8, 5.6) };
        } else {
            let kind = self.draw_move(mini, local_hour, music_playing);
            self.action = self.build_action(kind, mini, cursor, view_w, view_h);
            if matches!(kind, MoveKind::Hopak | MoveKind::Disco | MoveKind::Breakdance | MoveKind::Dab | MoveKind::Wiggle | MoveKind::Wave) {
                self.say_for_dance(mini);
            }
        }
    }

    fn make_sleigh_draw(x: f32, y: f32, scale: f32, angle: f32, frame: u32, dir: f32) -> SpriteDraw {
        SpriteDraw { x, y, width: SLEIGH_W * scale, height: SLEIGH_H * scale, angle, frame, flip_x: dir < 0.0 }
    }

    /// Triggers the festive Jan 1 midnight New Year fireworks barrage (14 rockets across the sky)!
    pub fn trigger_new_year_barrage(&mut self) {
        if !self.ny_celebrated {
            self.ny_celebrated = true;
            self.ny_barrage_left = 14;
            self.ny_barrage_timer = 0.0;
            self.say(SP_HOHO_BOLD, 3.8, false, true);
        }
    }

    fn step_buddy(
        &mut self,
        dt: f32,
        dock: DockZone,
        dock_hover: [f32; 4],
        cursor: Option<(f32, f32)>,
        ev: &mut SantaEvents,
    ) -> Option<SpriteDraw> {
        let mut b = self.buddy?;
        b.age += dt;
        if b.age >= b.life {
            self.buddy = None;
            ev.dirty = true;
            return None;
        }
        // Local dock hover arch lift under the snowman buddy too!
        let (arch, _) = dock_wave(b.x, dock_hover);
        let ground_y = dock.top + arch;

        // Cursor sweep scatters the mini-snowman into a cloud of snow — Santa gasps "Oops!"!
        if b.age > 0.8
            && let Some((cx, cy)) = cursor
            && (cx - b.x).abs() < 34.0
            && cy >= ground_y - 10.0
            && cy <= ground_y + 56.0
        {
            self.buddy = None;
            ev.splash = Some((b.x, 1.55));
            ev.trail = Some((b.x, ground_y + 22.0, 1.15));
            ev.dirty = true;
            ev.lively = true;
            if matches!(self.journey, Journey::OnDock { .. }) && !matches!(self.action, Action::Jump { .. } | Action::Firework { .. }) {
                self.dir = if b.x >= self.x { 1.0 } else { -1.0 };
                self.action = Action::Surprised { elapsed: 0.0, duration: 2.0 };
                self.say(SP_OOPS, 2.4, false, true);
            }
            return None;
        }

        // Occasional cheerful twig-wave & blink
        if b.waving > 0.0 {
            b.waving = (b.waving - dt).max(0.0);
        } else {
            b.wave_timer -= dt;
            if b.wave_timer <= 0.0 {
                b.waving = self.range(1.4, 2.2);
                b.wave_timer = self.range(5.0, 10.0);
            }
        }
        // Smooth pop-in on creation and gentle melt at end of life
        let pop = smoothstep01(b.age / 0.35);
        let melt = smoothstep01((b.life - b.age) / 4.5);
        let scale = pop * (0.2 + 0.8 * melt);
        let frame = if b.waving > 0.0 && ((b.age * 4.5) as u32 % 2 == 0) {
            SC_BUDDY_WAVE
        } else {
            SC_BUDDY_IDLE
        };
        let sway = if b.waving > 0.0 { (b.age * 9.0).sin() * 0.07 } else { (b.age * 1.8).sin() * 0.025 };
        self.buddy = Some(b);
        ev.dirty = true;
        Some(SpriteDraw {
            x: b.x,
            y: ground_y - 3.0,
            width: SCENES_W * scale,
            height: SCENES_H * scale,
            angle: sway,
            frame,
            flip_x: false,
        })
    }

    fn step_exit_sleigh(&mut self, dt: f32, ev: &mut SantaEvents) -> Option<SpriteDraw> {
        let mut ex = self.exit_sleigh?;
        ex.elapsed += dt;
        if ex.elapsed >= ex.dur {
            self.exit_sleigh = None;
            return None;
        }
        let u = ex.elapsed / ex.dur;
        let ((sx, sy), (vx, vy)) = cubic(ex.p0, ex.p1, ex.p2, ex.p3, u);
        let dir = if vx.abs() > 1.0 { vx.signum() } else { (ex.p3.0 - ex.p0.0).signum().max(-1.0) };
        let bank = (vy.atan2(vx.abs().max(1.0)) * dir).clamp(-0.42, 0.42);
        let frame = SF_EMPTY_G0 + ((ex.elapsed * 12.0) as u32 % 3);
        self.trail_acc += dt;
        if self.trail_acc >= 0.065 {
            self.trail_acc = 0.0;
            ev.trail = Some((sx - dir * 50.0 * ex.scale, sy + 14.0 * ex.scale, 0.45 * ex.scale));
        }
        ev.dirty = true;
        ev.lively = true;
        self.exit_sleigh = Some(ex);
        Some(Self::make_sleigh_draw(sx, sy, ex.scale, bank, frame, dir))
    }

    /// Steps the rare overhead Parachute Gift Drop event! Returns `(sleigh_draw, parachute_prop_draw, caught)`.
    fn step_parachute(&mut self, dt: f32, view_w: f32, dock: DockZone, ev: &mut SantaEvents) -> (Option<SpriteDraw>, Option<SpriteDraw>, bool) {
        let Some(mut p) = self.parachute else {
            return (None, None, false);
        };
        ev.dirty = true;
        ev.lively = true;

        // 1. Sleigh flies across the upper sky dropping the parachute gift mid-way!
        p.sleigh_t += dt;
        let sleigh_draw = if p.sleigh_t < p.sleigh_dur {
            let u = p.sleigh_t / p.sleigh_dur;
            let start_x = if p.sleigh_dir > 0.0 { -160.0 } else { view_w + 160.0 };
            let end_x = if p.sleigh_dir > 0.0 { view_w + 160.0 } else { -160.0 };
            let sx = start_x + (end_x - start_x) * u;
            let sy = p.sleigh_y + (u * PI).sin() * 34.0;
            let bank = (u * PI).cos() * 0.14 * p.sleigh_dir;
            let scale = 0.72;
            if !p.dropped && ((p.sleigh_dir > 0.0 && sx >= p.drop_x) || (p.sleigh_dir < 0.0 && sx <= p.drop_x)) {
                p.dropped = true;
                p.gift_y = sy - 16.0;
                p.gift_vy = -125.0;
            }
            self.trail_acc += dt;
            if self.trail_acc >= 0.055 {
                self.trail_acc = 0.0;
                ev.trail = Some((sx - p.sleigh_dir * 60.0 * scale, sy + 14.0 * scale, 0.55 * scale));
            }
            let frame = SF_EMPTY_G0 + ((p.sleigh_t * 12.0) as u32 % 3);
            Some(Self::make_sleigh_draw(sx, sy, scale, bank, frame, p.sleigh_dir))
        } else {
            if !p.dropped {
                p.dropped = true;
                p.gift_y = p.sleigh_y - 16.0;
                p.gift_vy = -125.0;
            }
            None
        };

        // 2. Parachute gently floats & swings down like a pendulum toward the dock!
        let mut prop_draw = None;
        let mut caught = false;
        if p.dropped {
            p.sway_t += dt;
            // Gentle terminal velocity with parachute drag
            p.gift_vy = (p.gift_vy + (-132.0 - p.gift_vy) * (1.0 - (-dt * 2.5).exp())).clamp(-165.0, -70.0);
            p.gift_y += p.gift_vy * dt;
            let sway_x = (p.sway_t * 2.1).sin() * 24.0;
            let (lo, hi) = inset_span(dock.left, dock.right, MARGIN);
            let gx = (p.drop_x + sway_x).clamp(lo, hi);
            let sway_angle = (p.sway_t * 2.1).cos() * 0.14;

            // Santa notices the falling parachute and dashes over to catch it!
            if !matches!(self.action, Action::CatchCelebrate { .. } | Action::Jump { .. }) {
                let dx = gx - self.x;
                if dx.abs() > 26.0 {
                    self.action = Action::Walk { target: gx, speed: 175.0, phase: (p.sway_t * 12.0), gait: WalkGait::Dash };
                }
            }

            if p.gift_y <= dock.top + 34.0 {
                caught = true;
                self.x = gx;
                ev.splash = Some((gx, 1.35));
                let fr = if self.next_f32() < 0.55 { SP_NICE } else { SP_HOHO_BOLD };
                self.say(fr, 2.8, false, true);
                self.action = Action::CatchCelebrate { elapsed: 0.0, duration: 3.4 };
            } else {
                prop_draw = Some(SpriteDraw {
                    x: gx,
                    y: p.gift_y,
                    width: SCENES_W * 0.85,
                    height: SCENES_H * 0.85,
                    angle: sway_angle,
                    frame: SC_PARACHUTE,
                    flip_x: false,
                });
            }
        }

        if caught {
            self.parachute = None;
        } else {
            self.parachute = Some(p);
        }
        (sleigh_draw, prop_draw, caught)
    }

    /// Steps current grounded action. Returns `(SpriteDraw, is_wide_scene)`.
    #[allow(clippy::too_many_arguments)]
    fn step_grounded_action(
        &mut self,
        dt: f32,
        min_x: f32,
        max_x: f32,
        ground_y: f32,
        scale: f32,
        arch_lift: f32,
        wave_slope: f32,
        mini: bool,
        local_hour: u32,
        music_playing: bool,
        cursor: Option<(f32, f32)>,
        view_w: f32,
        view_h: f32,
        ev: &mut SantaEvents,
    ) -> (Option<SpriteDraw>, bool, Option<SnowballDraw>) {
        self.blink_timer -= dt;
        let blinking = self.blink_timer < 0.18;
        if self.blink_timer <= 0.0 {
            self.blink_timer = self.range(2.2, 4.8);
        }

        let mut frame = F_IDLE;
        let mut is_scene = false;
        let mut hide_santa = false;
        let mut snowball_draw: Option<SnowballDraw> = None;
        let mut hop_y = 0.0_f32;
        let mut sx = 1.0_f32;
        let mut sy = 1.0_f32;
        let mut angle = (wave_slope * 0.45).clamp(-0.22, 0.22);
        let mut grounded = true;
        let mut finished_just_walked: Option<bool> = None;
        let mut pending_say: Option<(u32, f32, bool)> = None;
        let mut morph_to_snowball = false;
        let mut trigger_star_burst: f32 = 0.0;

        match &mut self.action {
            Action::Idle { elapsed, duration } => {
                *elapsed += dt;
                let breath = (*elapsed * 2.2).sin();
                sy = 1.0 + breath * 0.025;
                sx = 1.0 - breath * 0.015;
                frame = if !mini && arch_lift > 4.0 {
                    F_SURF
                } else if blinking {
                    F_BLINK
                } else {
                    F_IDLE
                };
                ev.lively |= arch_lift > 0.5;
                if *elapsed >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::Walk { target, speed, phase, gait } => {
                let target = target.clamp(min_x, max_x);
                let dx = target - self.x;
                let step = *speed * dt;
                if *gait != WalkGait::Stroll {
                    ev.lively = true;
                }
                if dx.abs() <= step {
                    self.x = target;
                    finished_just_walked = Some(true);
                } else {
                    self.dir = dx.signum();
                    self.x += self.dir * step;
                }
                let (cadence, hop_amp, lean) = match *gait {
                    WalkGait::Stroll => (0.105, 2.4, 0.025),
                    WalkGait::Brisk => (0.115, 4.6, 0.055),
                    WalkGait::Dash => (0.130, 8.2, 0.13),
                };
                *phase += dt * (*speed * if mini { cadence * 1.45 } else { cadence });
                frame = if (*phase as i32) & 1 == 0 { F_WALK1 } else { F_WALK2 };
                hop_y = (*phase * PI).sin().abs() * hop_amp * scale;
                angle += match *gait {
                    WalkGait::Dash => -self.dir * lean + (*phase * PI).sin() * 0.06,
                    _ => (*phase * PI).sin() * lean,
                };
                if !mini {
                    let stride = if *gait == WalkGait::Dash { STRIDE * 1.25 } else { STRIDE };
                    while (self.x - self.last_step_x).abs() >= stride {
                        let sdir = (self.x - self.last_step_x).signum();
                        self.last_step_x += sdir * stride;
                        let side = if self.next_left { 1.0 } else { 2.0 };
                        self.next_left = !self.next_left;
                        ev.push_step(self.last_step_x, sdir * side);
                    }
                    // At full sprint speed with open dock runway, curl into a giant snow-gathering snowball!
                    if self.tuning.snowball_roll && *gait == WalkGait::Dash && *phase >= 4.2 && dx.abs() >= 250.0 && self.parachute.is_none() {
                        morph_to_snowball = true;
                    }
                }
            }
            Action::Jump { elapsed, crouch, air, land, height, vx, flip, wave, landed } => {
                *elapsed += dt;
                ev.lively = true;
                let t = *elapsed;
                if t < *crouch {
                    let u = t / *crouch;
                    frame = if *wave { F_SURF } else { F_CROUCH };
                    sx = 1.0 + 0.18 * u;
                    sy = 1.0 - 0.16 * u;
                } else if t < *crouch + *air {
                    let u = (t - *crouch) / *air;
                    grounded = false;
                    self.x = (self.x + *vx * dt).clamp(min_x, max_x);
                    frame = if *wave && !*flip && u < 0.25 { F_SURF } else { F_JUMP };
                    hop_y = 4.0 * u * (1.0 - u) * *height;
                    if *flip {
                        angle = smoothstep01(u) * TAU * self.dir;
                    } else {
                        sx = 0.89 + 0.11 * (u - 0.5).abs() * 2.0;
                        sy = 1.13 - 0.13 * (u - 0.5).abs() * 2.0;
                        if *wave {
                            angle = (u * PI).sin() * 0.16 * self.dir;
                        }
                    }
                } else if t < *crouch + *air + *land {
                    let u = (t - *crouch - *air) / *land;
                    if !*landed {
                        *landed = true;
                        if !mini {
                            ev.splash = Some((self.x, if *flip { 1.45 } else { 1.05 }));
                            ev.push_step(self.x - 8.0, self.dir * 1.0);
                            ev.push_step(self.x + 8.0, self.dir * 2.0);
                            self.last_step_x = self.x;
                        }
                    }
                    frame = F_CROUCH;
                    let rebound = 1.0 - u;
                    sx = 1.0 + 0.24 * rebound;
                    sy = 1.0 - 0.22 * rebound;
                } else {
                    finished_just_walked = Some(false);
                }
            }
            Action::Hopak { elapsed, duration, last_beat } => {
                *elapsed += dt;
                ev.lively = true;
                let beat_f = *elapsed * 5.2;
                let beat = beat_f.floor() as i32;
                let frac = beat_f - beat as f32;
                frame = if beat & 1 == 0 { F_HOPAK_L } else { F_HOPAK_R };
                hop_y = (frac * PI).sin() * 13.0 * scale;
                if hop_y > 3.5 * scale {
                    grounded = false;
                }
                let squash = (frac * PI).sin();
                sx = 1.09 - 0.15 * squash;
                sy = 0.91 + 0.15 * squash;
                angle = if beat & 1 == 0 { 0.09 } else { -0.09 };
                if !mini && beat != *last_beat {
                    *last_beat = beat;
                    let side = if beat & 1 == 0 { 1.0 } else { 2.0 };
                    let off = if beat & 1 == 0 { -8.0 } else { 8.0 };
                    ev.push_step(self.x + off, self.dir * side);
                }
                if *elapsed >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::Disco { elapsed, duration, last_beat } => {
                *elapsed += dt;
                ev.lively = true;
                let beat_f = *elapsed * 4.0;
                let beat = beat_f.floor() as i32;
                let frac = beat_f - beat as f32;
                frame = if beat & 1 == 0 { F_DISCO_L } else { F_DISCO_R };
                let bounce = (frac * PI).sin();
                hop_y = bounce * 5.5 * scale;
                sx = 1.05 - 0.09 * bounce;
                sy = 0.95 + 0.09 * bounce;
                angle = if beat & 1 == 0 { -0.15 } else { 0.15 } * (0.45 + 0.55 * bounce);
                if !mini && beat != *last_beat && beat % 2 == 0 {
                    *last_beat = beat;
                    let side = if self.next_left { 1.0 } else { 2.0 };
                    self.next_left = !self.next_left;
                    ev.push_step(self.x, self.dir * side);
                }
                if *elapsed >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::Breakdance { elapsed, duration, last_beat, popped } => {
                *elapsed += dt;
                ev.lively = true;
                let intro = 0.24;
                let outro = 0.28;
                let t = *elapsed;
                if t < intro {
                    let u = t / intro;
                    grounded = false;
                    frame = if u < 0.45 { F_CROUCH } else { F_BREAK_L };
                    hop_y = (u * PI).sin() * 18.0 * scale;
                    angle = if u < 0.45 { u * PI } else { (1.0 - u) * 0.4 };
                } else if t < *duration - outro {
                    let dt_d = t - intro;
                    let beat_f = dt_d * 5.4;
                    let beat = beat_f.floor() as i32;
                    let frac = beat_f - beat as f32;
                    frame = if beat & 1 == 0 { F_BREAK_L } else { F_BREAK_R };
                    hop_y = (frac * PI).sin() * 5.0 * scale;
                    angle = (dt_d * 9.0).sin() * 0.14;
                    sx = 1.04 - 0.06 * (frac * PI).sin();
                    sy = 0.96 + 0.06 * (frac * PI).sin();
                    if !mini && beat != *last_beat {
                        *last_beat = beat;
                        let side = if beat & 1 == 0 { 1.0 } else { 2.0 };
                        ev.push_step(self.x + if beat & 1 == 0 { -7.0 } else { 7.0 }, self.dir * side);
                    }
                } else if t < *duration {
                    let u = (t - (*duration - outro)) / outro;
                    grounded = false;
                    frame = if u < 0.65 { F_JUMP } else { F_CROUCH };
                    hop_y = (u * PI).sin() * 28.0 * scale;
                    angle = (1.0 - u) * PI * self.dir;
                    if u > 0.85 && !*popped {
                        *popped = true;
                        if !mini {
                            ev.splash = Some((self.x, 1.15));
                        }
                    }
                } else {
                    finished_just_walked = Some(false);
                }
            }
            Action::Dab { elapsed, duration, flipped_mid } => {
                *elapsed += dt;
                let half = *duration * 0.5;
                if *elapsed >= half && !*flipped_mid {
                    *flipped_mid = true;
                    self.dir = -self.dir;
                }
                let local = if *elapsed < half { *elapsed } else { *elapsed - half };
                if local < 0.34 {
                    ev.lively = true;
                }
                if local < 0.14 {
                    frame = F_CROUCH;
                    let u = local / 0.14;
                    sx = 1.0 + 0.16 * u;
                    sy = 1.0 - 0.14 * u;
                } else if local < 0.34 {
                    let u = (local - 0.14) / 0.20;
                    frame = F_DAB;
                    hop_y = (u * PI).sin() * 16.0 * scale;
                    angle = 0.14 * self.dir * (u * PI).sin();
                    if u < 0.5 {
                        grounded = false;
                    }
                } else {
                    frame = F_DAB;
                    let u = (local - 0.34) / (half - 0.34).max(0.1);
                    angle = 0.10 * self.dir * (1.0 - 0.4 * u);
                    sy = 1.0 + (u * PI * 2.0).sin() * 0.03;
                }
                if *elapsed >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::Wiggle { elapsed, duration, last_beat } => {
                *elapsed += dt;
                ev.lively = true;
                frame = F_WIGGLE;
                let wig = (*elapsed * 15.0).sin();
                angle = wig * 0.18;
                hop_y = (*elapsed * 10.0).sin().abs() * 6.5 * scale;
                sx = 1.0 + wig.abs() * 0.09;
                sy = 1.0 - wig.abs() * 0.07;
                let beat = (*elapsed * 5.5).floor() as i32;
                if !mini && beat != *last_beat {
                    *last_beat = beat;
                    let side = if self.next_left { 1.0 } else { 2.0 };
                    self.next_left = !self.next_left;
                    ev.push_step(self.x + wig * 5.0, self.dir * side);
                }
                if *elapsed >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::Wave { elapsed, duration } => {
                *elapsed += dt;
                frame = F_WAVE;
                let bob = (*elapsed * 6.4).sin().abs();
                hop_y = bob * 5.5 * scale;
                angle = (*elapsed * 6.4).sin() * 0.08;
                if *elapsed >= *duration {
                    finished_just_walked = Some(false);
                }
            }

            // ============ 12 PROP SCENES + RARE EVENTS (scenes_atlas.bin) ============
            Action::Cookie { elapsed, duration, said } => {
                *elapsed += dt;
                is_scene = true;
                let t = *elapsed;
                if t < 1.1 {
                    frame = SC_COOKIE_HOLD;
                    hop_y = (t * 5.0).sin().abs() * 2.5;
                } else {
                    if !*said {
                        *said = true;
                        pending_say = Some((SP_OM_NOM, 2.8, true));
                    }
                    let chew = ((t - 1.1) * 3.2) as u32;
                    frame = if chew % 2 == 0 { SC_COOKIE_BITE } else { SC_COOKIE_MUNCH };
                    let b = ((t - 1.1) * 6.4 * PI).sin().abs();
                    sx = 1.0 + b * 0.035;
                    sy = 1.0 - b * 0.025;
                    angle = ((t - 1.1) * 4.2).sin() * 0.035;
                }
                if t >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::Milk { elapsed, duration, said } => {
                *elapsed += dt;
                is_scene = true;
                let t = *elapsed;
                if t < 1.35 {
                    frame = SC_MILK_HOLD;
                    sy = 1.0 + (t * 3.5).sin() * 0.02;
                } else if t < *duration - 2.0 {
                    frame = SC_MILK_CHUG;
                    let glug = ((t - 1.35) * 6.8).sin();
                    angle = -0.05 * self.dir + glug * 0.03;
                    sy = 1.0 + glug.abs() * 0.03;
                } else {
                    frame = SC_MILK_DONE;
                    if !*said {
                        *said = true;
                        pending_say = Some((SP_AHHH, 2.4, true));
                    }
                    hop_y = ((t - (*duration - 2.0)) * 5.8).sin().abs() * 3.5;
                }
                if t >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::BedNap { elapsed, duration, startled, spawned, said } => {
                *elapsed += dt;
                is_scene = true;
                let t = *elapsed;
                if !*spawned {
                    *spawned = true;
                    ev.splash = Some((self.x, 0.95));
                }
                if *startled {
                    ev.lively = true;
                    frame = SC_BED_WAKE;
                    let u = (t / *duration).clamp(0.0, 1.0);
                    hop_y = (u * PI).sin() * 14.0;
                    sx = 1.0 - (u * PI).sin() * 0.06;
                    sy = 1.0 + (u * PI).sin() * 0.08;
                    if t >= *duration {
                        ev.splash = Some((self.x, 1.1));
                        finished_just_walked = Some(false);
                    }
                } else {
                    if t > 0.8 && !*said {
                        *said = true;
                        pending_say = Some((SP_ZZZ, (*duration - 1.5).clamp(3.0, 5.5), true));
                    }
                    let breath_phase = (t * 1.15) as u32;
                    frame = if breath_phase % 2 == 0 { SC_BED_SLEEP0 } else { SC_BED_SLEEP1 };
                    angle = 0.0;
                    if t >= *duration {
                        ev.splash = Some((self.x, 0.85));
                        finished_just_walked = Some(false);
                    }
                }
            }
            Action::Scroll { elapsed, duration, said } => {
                *elapsed += dt;
                is_scene = true;
                let t = *elapsed;
                if t < *duration * 0.38 {
                    frame = SC_SCROLL_READ;
                    angle = (t * 2.2).sin() * 0.025;
                } else if t < *duration - 2.1 {
                    frame = SC_SCROLL_THINK;
                    angle = (t * 3.0).sin() * 0.035;
                } else {
                    frame = SC_SCROLL_NICE;
                    if !*said {
                        *said = true;
                        pending_say = Some((SP_NICE, 2.4, true));
                    }
                    hop_y = ((t - (*duration - 2.1)) * 6.5).sin().abs() * 4.5;
                }
                if t >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::Campfire { elapsed, duration, said } => {
                *elapsed += dt;
                is_scene = true;
                let t = *elapsed;
                if t > 1.2 && !*said {
                    *said = true;
                    pending_say = Some((SP_COZY, 3.2, true));
                }
                frame = SC_FIRE_0 + ((t * 7.2) as u32 % 3);
                sy = 1.0 + (t * 2.6).sin() * 0.015;
                if t >= *duration {
                    ev.splash = Some((self.x + self.dir * 26.0, 0.7));
                    finished_just_walked = Some(false);
                }
            }
            Action::Snowball { elapsed, duration, thrown, target_x, target_y } => {
                *elapsed += dt;
                is_scene = true;
                ev.lively = true;
                let t = *elapsed;
                if t < 1.05 {
                    frame = SC_SNOW_SCOOP;
                    let pack = (t * 11.0).sin();
                    sx = 1.0 + pack.abs() * 0.05;
                    sy = 1.0 - pack.abs() * 0.04;
                } else if t < 1.72 {
                    frame = SC_SNOW_WIND;
                    let u = (t - 1.05) / 0.67;
                    angle = -0.14 * self.dir * u;
                } else {
                    frame = SC_SNOW_THROW;
                    if !*thrown {
                        *thrown = true;
                        let launch_x = self.x + self.dir * 32.0;
                        let launch_y = ground_y + 52.0;
                        let flight_t = 0.72_f32;
                        let vx = ((*target_x - launch_x) / flight_t).clamp(-1250.0, 1250.0);
                        let vy = ((*target_y - launch_y + 0.5 * 2500.0 * flight_t * flight_t) / flight_t).clamp(760.0, 2050.0);
                        ev.snowball = Some((launch_x, launch_y, vx, vy));
                        pending_say = Some((SP_HOHO_BOLD, 2.2, true));
                    }
                    let u = ((t - 1.72) / (*duration - 1.72).max(0.2)).clamp(0.0, 1.0);
                    angle = 0.14 * self.dir * (1.0 - u);
                }
                if t >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::Gamer { elapsed, duration, busted, said } => {
                *elapsed += dt;
                is_scene = true;
                let t = *elapsed;
                if *busted {
                    ev.lively = true;
                    frame = SC_GAMER_BUSTED;
                    angle = (t * 4.2).sin() * 0.04;
                    if t >= *duration {
                        finished_just_walked = Some(false);
                    }
                } else {
                    let press = (t * 4.8) as u32;
                    frame = if press % 2 == 0 { SC_GAMER_0 } else { SC_GAMER_1 };
                    angle = (t * 7.2).sin() * 0.032;
                    if t > *duration - 2.2 && !*said {
                        *said = true;
                        pending_say = Some((SP_GG, 2.4, true));
                    }
                    if t >= *duration {
                        finished_just_walked = Some(false);
                    }
                }
            }
            Action::Guitar { elapsed, duration, last_beat, said } => {
                *elapsed += dt;
                is_scene = true;
                ev.lively = true;
                let t = *elapsed;
                if t > 0.5 && !*said {
                    *said = true;
                    pending_say = Some((SP_ROCK_ON, 2.8, true));
                }
                let beat_f = t * 5.0;
                let beat = beat_f.floor() as i32;
                let frac = beat_f - beat as f32;
                frame = SC_GUITAR_0 + (beat.unsigned_abs() % 3);
                hop_y = (frac * PI).sin() * 7.5;
                angle = if beat & 1 == 0 { -0.09 } else { 0.09 };
                if beat != *last_beat && beat % 2 == 0 {
                    *last_beat = beat;
                    ev.push_step(self.x, self.dir * if beat & 2 == 0 { 1.0 } else { 2.0 });
                }
                if t >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::Juggle { elapsed, duration, will_bonk, bonked } => {
                *elapsed += dt;
                is_scene = true;
                let t = *elapsed;
                let bonk_at = *duration - 1.6;
                if *will_bonk && t >= bonk_at {
                    frame = SC_JUGGLE_BONK;
                    if !*bonked {
                        *bonked = true;
                        ev.splash = Some((self.x, 0.8));
                        pending_say = Some((SP_OOPS, 2.2, true));
                    }
                    let u = ((t - bonk_at) / 0.25).clamp(0.0, 1.0);
                    sx = 1.0 + (1.0 - u) * 0.14;
                    sy = 1.0 - (1.0 - u) * 0.12;
                } else {
                    let beat = (t * 4.5) as u32;
                    frame = if beat % 2 == 0 { SC_JUGGLE_0 } else { SC_JUGGLE_1 };
                    hop_y = (t * 4.5 * PI).sin().abs() * 4.0;
                    angle = (t * 4.5 * PI).sin() * 0.045;
                }
                if t >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::SnowAngel { elapsed, duration, faceplant, splashed, said } => {
                *elapsed += dt;
                is_scene = true;
                let t = *elapsed;
                if *faceplant {
                    frame = SC_FACEPLANT;
                    if !*splashed {
                        *splashed = true;
                        ev.splash = Some((self.x, 1.4));
                        pending_say = Some((SP_OOPS, 2.6, true));
                    }
                    angle = (t * 10.0).sin() * 0.07;
                    sy = 1.0 + (t * 10.0).cos() * 0.03;
                } else {
                    if !*said && t > 0.4 {
                        *said = true;
                        pending_say = Some((SP_WHEEE, 2.6, true));
                    }
                    let beat = (t * 3.6) as u32;
                    frame = if beat % 2 == 0 { SC_ANGEL_0 } else { SC_ANGEL_1 };
                    angle = (t * 3.6 * PI).sin() * 0.04;
                }
                if t >= *duration {
                    ev.splash = Some((self.x, 0.9));
                    finished_just_walked = Some(false);
                }
            }
            Action::Fishing { elapsed, duration, jackpot, caught_said } => {
                *elapsed += dt;
                is_scene = true;
                let t = *elapsed;
                if t < *duration * 0.45 {
                    frame = SC_FISH_WAIT;
                    sy = 1.0 + (t * 2.2).sin() * 0.015;
                } else if t < *duration - 2.3 {
                    frame = SC_FISH_BITE;
                    angle = (t * 15.0).sin() * 0.065;
                    sx = 1.0 + (t * 15.0).sin().abs() * 0.035;
                } else {
                    frame = if *jackpot { SC_FISH_GIFT } else { SC_FISH_BOOT };
                    if !*caught_said {
                        *caught_said = true;
                        ev.splash = Some((self.x + self.dir * 38.0, 0.95));
                        pending_say = Some((if *jackpot { SP_NICE } else { SP_OOPS }, 2.4, true));
                    }
                    if *jackpot {
                        hop_y = ((t - (*duration - 2.3)) * 6.5).sin().abs() * 5.5;
                    }
                }
                if t >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::MusicVibe { elapsed, duration, last_beat, said } => {
                *elapsed += dt;
                is_scene = true;
                let t = *elapsed;
                if t > 0.4 && !*said {
                    *said = true;
                    pending_say = Some((SP_VIBE, 2.8, true));
                }
                // Head-nodding groove at ~120 BPM (2 Hz beat)!
                let beat_f = t * 4.0;
                let beat = beat_f.floor() as i32;
                let frac = beat_f - beat as f32;
                frame = if beat & 1 == 0 { SC_HEADPHONES_0 } else { SC_HEADPHONES_1 };
                let groove = (frac * PI).sin();
                hop_y = groove * 5.0;
                angle = if beat & 1 == 0 { -0.08 } else { 0.08 } * (0.4 + 0.6 * groove);
                sx = 1.03 - 0.05 * groove;
                sy = 0.97 + 0.05 * groove;
                if beat != *last_beat && beat % 2 == 0 {
                    *last_beat = beat;
                    ev.push_step(self.x, self.dir * if beat & 2 == 0 { 1.0 } else { 2.0 });
                }
                if t >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::Firework { elapsed, duration, rockets_fired, said } => {
                *elapsed += dt;
                is_scene = true;
                ev.lively = true;
                let t = *elapsed;
                if t < 1.35 {
                    frame = SC_FIREWORK_LIGHT;
                    // Sizzling fuse sparkler right at the rocket base!
                    ev.sparkler = Some((self.x + self.dir * 24.0, ground_y + 20.0));
                    angle = (t * 9.0).sin() * 0.03;
                } else {
                    frame = SC_FIREWORK_SPARK;
                    // Live crackling golden sparkler wand in Santa's raised hand!
                    ev.sparkler = Some((self.x + self.dir * 28.0, ground_y + 62.0));
                    hop_y = ((t - 1.35) * 6.5).sin().abs() * 5.5;
                    angle = ((t - 1.35) * 4.5).sin() * 0.06;
                    if !*said {
                        *said = true;
                        pending_say = Some((SP_BOOM, 2.8, true));
                    }
                    // Launch 3 real Snowhush fireworks rockets staggered into the sky!
                    let target_rockets = if t < 2.0 {
                        1
                    } else if t < 2.75 {
                        2
                    } else {
                        3
                    };
                    if *rockets_fired < target_rockets {
                        *rockets_fired += 1;
                        let rx = (self.x + (*rockets_fired as f32 - 2.0) * 90.0).clamp(160.0, view_w - 160.0);
                        ev.firework = Some((rx, ground_y + 38.0));
                    }
                }
                if t >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::CatchCelebrate { elapsed, duration } => {
                *elapsed += dt;
                is_scene = true;
                ev.lively = true;
                frame = SC_CATCH_GIFT;
                hop_y = (*elapsed * 6.2).sin().abs() * 9.0;
                angle = (*elapsed * 6.2).sin() * 0.07;
                if *elapsed >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::BuildSnowman { elapsed, duration, spawned } => {
                *elapsed += dt;
                is_scene = true;
                frame = SC_BUILD_SNOWMAN;
                let t = *elapsed;
                let pat = (t * 6.5).sin().abs();
                sx = 1.0 + pat * 0.03;
                sy = 1.0 - pat * 0.025;
                if t >= *duration * 0.72 && !*spawned {
                    *spawned = true;
                    let bx = (self.x + self.dir * 38.0).clamp(min_x, max_x);
                    ev.splash = Some((bx, 0.9));
                    pending_say = Some((SP_NICE, 2.3, true));
                    self.buddy = Some(BuddySnowman {
                        x: bx,
                        age: 0.0,
                        life: 165.0,
                        wave_timer: 2.5,
                        waving: 1.8,
                    });
                }
                if t >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::Surprised { elapsed, duration } => {
                *elapsed += dt;
                is_scene = true;
                ev.lively = true;
                frame = SC_SANTA_SURPRISED;
                let u = (*elapsed / 0.45).clamp(0.0, 1.0);
                hop_y = if *elapsed < 0.45 { (u * PI).sin() * 20.0 } else { 0.0 };
                angle = (*elapsed * 14.0).sin() * 0.05 * (1.0 - (*elapsed / *duration).clamp(0.0, 1.0));
                if *elapsed >= *duration {
                    finished_just_walked = Some(false);
                }
            }
            Action::SnowballRoll {
                stage,
                elapsed,
                speed,
                phase,
                radius,
                roll_angle,
                roll_dur,
                said_go,
                popped,
            } => {
                ev.lively = true;
                ev.dirty = true;
                if *stage == 0 {
                    // Stage 0: Turbo sprint acceleration up to max speed!
                    if *elapsed == 0.0 {
                        let room_ahead = if self.dir > 0.0 { max_x - self.x } else { self.x - min_x };
                        let room_behind = if self.dir > 0.0 { self.x - min_x } else { max_x - self.x };
                        if room_ahead < 340.0 && room_behind > room_ahead {
                            self.dir = -self.dir;
                        }
                    }
                    *elapsed += dt;
                    *speed = (*speed + dt * 225.0).min(305.0);
                    let step = *speed * dt;
                    self.x = (self.x + self.dir * step).clamp(min_x, max_x);
                    *phase += dt * (*speed * 0.14);
                    frame = if (*phase as i32) & 1 == 0 { F_WALK1 } else { F_WALK2 };
                    hop_y = (*phase * PI).sin().abs() * 8.5 * scale;
                    angle = -self.dir * 0.21 + (*phase * PI).sin() * 0.07;
                    if !*said_go {
                        *said_go = true;
                        pending_say = Some((SP_LETS_GO, 1.9, true));
                    }
                    trigger_star_burst = trigger_star_burst.max(0.50);
                    while (self.x - self.last_step_x).abs() >= STRIDE * 1.15 {
                        let sdir = (self.x - self.last_step_x).signum();
                        self.last_step_x += sdir * STRIDE * 1.15;
                        let side = if self.next_left { 1.0 } else { 2.0 };
                        self.next_left = !self.next_left;
                        ev.push_step(self.last_step_x, sdir * side);
                    }
                    let near_edge = (self.dir > 0.0 && self.x >= max_x - 160.0) || (self.dir < 0.0 && self.x <= min_x + 160.0);
                    if *elapsed >= 0.68 || (*speed >= 285.0 && *elapsed >= 0.45) || near_edge {
                        *stage = 1;
                        *elapsed = 0.0;
                        *radius = 27.0;
                        *roll_angle = 0.0;
                        ev.splash = Some((self.x, 1.1));
                    }
                } else if *stage == 1 {
                    // Stage 1: Curled inside giant rolling snowball, scooping up settled dock snow & growing!
                    *elapsed += dt;
                    let curl = smoothstep01(*elapsed / 0.18);
                    hide_santa = curl >= 1.0;
                    grounded = false;
                    *speed = (*speed - dt * 16.0).max(210.0);
                    let (lo, hi) = inset_span(min_x, max_x, 28.0);
                    let prev_x = self.x;
                    self.x = (prev_x + self.dir * *speed * dt).clamp(lo, hi);
                    let step = (self.x - prev_x).abs();
                    self.last_step_x = self.x;
                    *roll_angle -= (self.x - prev_x) / (*radius * scale).max(1.0);
                    *radius = (*radius + step * 0.048).min(58.0);
                    ev.scoop = Some((self.x, *radius * scale * 1.25));
                    self.trail_acc += dt;
                    if self.trail_acc >= 0.042 {
                        self.trail_acc = 0.0;
                        ev.trail = Some((self.x - self.dir * (*radius * scale * 0.72), ground_y + *radius * scale * 0.45, 0.85));
                    }
                    let growth = ((*radius - 27.0) / 31.0).clamp(0.0, 1.0);
                    // Tuck in at the same aspect ratio as the jumping sprite.
                    frame = F_JUMP;
                    sx = 1.0 + (2.0 * *radius / BASE_H - 1.0) * curl;
                    sy = sx;
                    angle = -self.dir * 0.21 * (1.0 - curl) + *roll_angle * curl;
                    snowball_draw = Some(SnowballDraw {
                        x: self.x,
                        y: ground_y - 4.0,
                        diameter: (BASE_H + (*radius * 2.0 - BASE_H) * curl) * scale,
                        opacity: curl,
                        roll_angle: *roll_angle,
                        crack: 0.0,
                        growth,
                    });
                    let hit_edge = (self.dir > 0.0 && self.x >= max_x - 42.0) || (self.dir < 0.0 && self.x <= min_x + 42.0);
                    if curl >= 1.0 && (*elapsed >= *roll_dur || *radius >= 57.5 || hit_edge) {
                        *stage = 2;
                        *elapsed = 0.0;
                    }
                } else if *stage == 2 {
                    // Stage 2: Brakes sharply, swells & cracks with icy glow right before exploding!
                    *elapsed += dt;
                    hide_santa = true;
                    grounded = false;
                    *speed *= (-dt * 9.0).exp();
                    let (lo, hi) = inset_span(min_x, max_x, 28.0);
                    let prev_x = self.x;
                    self.x = (prev_x + self.dir * *speed * dt).clamp(lo, hi);
                    *roll_angle -= (self.x - prev_x) / (*radius * scale).max(1.0);
                    let crack = smoothstep01(*elapsed / 0.34);
                    let swell = 1.0 + crack * 0.16 + (crack * PI * 6.0).sin().abs() * 0.04;
                    let growth = ((*radius - 27.0) / 31.0).clamp(0.0, 1.0);
                    trigger_star_burst = trigger_star_burst.max(0.75 + crack * 0.25);
                    snowball_draw = Some(SnowballDraw {
                        x: self.x,
                        y: ground_y - 4.0,
                        diameter: *radius * 2.0 * swell * scale,
                        opacity: 1.0,
                        roll_angle: *roll_angle,
                        crack,
                        growth,
                    });
                    if *elapsed >= 0.34 {
                        *stage = 3;
                        *elapsed = 0.0;
                    }
                } else {
                    // Stage 3: BOOM! Explosive snow burst in all directions & Santa pops out spinning!
                    *elapsed += dt;
                    if !*popped {
                        *popped = true;
                        ev.snowball_pop = Some((self.x, ground_y + *radius * scale * 0.85, *radius * scale));
                        ev.splash = Some((self.x, 1.85));
                        pending_say = Some((SP_BOOM, 2.5, true));
                        trigger_star_burst = 1.0;
                    }
                    let pop_air = 0.54;
                    if *elapsed < pop_air {
                        let u = (*elapsed / pop_air).clamp(0.0, 1.0);
                        grounded = false;
                        frame = F_JUMP;
                        hop_y = 4.0 * u * (1.0 - u) * 76.0;
                        angle = smoothstep01(u) * TAU * self.dir;
                        let emerge = smoothstep01(*elapsed / 0.16);
                        if emerge < 1.0 {
                            let swollen = *radius * 2.0 * 1.16;
                            snowball_draw = Some(SnowballDraw {
                                x: self.x,
                                y: ground_y - 4.0,
                                diameter: (swollen + (BASE_H - swollen) * emerge) * scale,
                                opacity: 1.0 - emerge,
                                roll_angle: *roll_angle,
                                crack: 1.0,
                                growth: ((*radius - 27.0) / 31.0).clamp(0.0, 1.0),
                            });
                        }
                    } else {
                        is_scene = true;
                        frame = SC_SANTA_SURPRISED;
                        let u = ((*elapsed - pop_air) / 0.56).clamp(0.0, 1.0);
                        angle = (u * PI * 4.0).sin() * 0.09 * (1.0 - u);
                        let rebound = smoothstep01(u / 0.15) * (1.0 - smoothstep01(u));
                        sx = 1.0 + rebound * 0.14;
                        sy = 1.0 - rebound * 0.11;
                    }
                    if *elapsed >= pop_air + 0.56 {
                        finished_just_walked = Some(false);
                    }
                }
            }
        }

        if trigger_star_burst > self.star_burst {
            self.star_burst = trigger_star_burst;
        }
        if let Some((sp_fr, sp_dur, force)) = pending_say {
            self.say(sp_fr, sp_dur, mini, force);
        }
        if grounded && !mini {
            ev.ground_x = Some(self.x);
        }
        if morph_to_snowball && self.next_f32() < 0.65 {
            self.action = self.start_snowball_roll(1, 265.0);
            self.say(SP_WHEEE, 2.1, false, true);
            ev.splash = Some((self.x, 1.05));
            ev.dirty = true;
        } else if let Some(just_walked) = finished_just_walked {
            self.pick_next(min_x, max_x, just_walked, mini, local_hour, music_playing, cursor, view_w, view_h);
            ev.dirty = true;
        }
        if hide_santa {
            return (None, false, snowball_draw);
        }
        let y_off = if mini { -1.0 + hop_y.min(3.0) } else { -3.0 + hop_y };
        let (bw, bh) = if is_scene { (SCENES_W, SCENES_H) } else { (BASE_W, BASE_H) };
        (
            Some(SpriteDraw {
                x: self.x,
                y: ground_y + y_off,
                width: bw * scale * sx,
                height: bh * scale * sy,
                angle,
                frame,
                flip_x: self.dir < 0.0,
            }),
            is_scene,
            snowball_draw,
        )
    }

    /// Updates occasional magical twinkling star backdrop & festive burst aura behind Santa.
    fn step_aura(&mut self, dt: f32, anchor_x: f32, anchor_y: f32, base_h: f32, mini: bool) -> Option<AuraDraw> {
        if mini || !self.tuning.magic_aura {
            self.star_intensity = 0.0;
            self.star_burst = 0.0;
            return None;
        }
        self.star_burst = (self.star_burst - dt * 0.85).max(0.0);
        if self.star_active > 0.0 {
            self.star_active = (self.star_active - dt).max(0.0);
        } else {
            self.star_timer -= dt;
            if self.star_timer <= 0.0 {
                self.star_active = self.range(3.6, 5.4);
                self.star_timer = self.range(13.0, 22.0);
                self.star_seed += 1.37;
            }
        }
        let festive_action = matches!(
            self.action,
            Action::SnowballRoll { .. }
                | Action::Firework { .. }
                | Action::MusicVibe { .. }
                | Action::Guitar { .. }
                | Action::Hopak { .. }
                | Action::Disco { .. }
                | Action::Breakdance { .. }
                | Action::CatchCelebrate { .. }
                | Action::Jump { flip: true, .. }
        );
        let target = if self.star_burst > 0.08 {
            1.0
        } else if festive_action {
            0.88
        } else if self.star_active > 0.0 {
            0.76
        } else {
            0.0
        };
        let rate = if target > self.star_intensity { 3.2 } else { 1.7 };
        self.star_intensity += (target - self.star_intensity) * (1.0 - (-dt * rate).exp());
        if self.star_intensity <= 0.01 {
            self.star_intensity = 0.0;
            return None;
        }
        let size = (base_h * 1.95).clamp(96.0, 260.0);
        Some(AuraDraw {
            x: anchor_x,
            y: anchor_y - size * 0.22,
            width: size * 1.12,
            height: size,
            intensity: self.star_intensity,
            burst: self.star_burst,
            seed: self.star_seed,
            palette: self.tuning.aura_palette,
        })
    }

    /// Checks if cursor `(cx, cy)` lies over Santa's grounded hitbox on the dock.
    fn hit_santa_dock(&self, cx: f32, cy: f32, ground_y: f32) -> bool {
        let scale = self.tuning.scale.clamp(0.65, 1.5);
        (cx - self.x).abs() <= 46.0 * scale && cy >= ground_y - 10.0 && cy <= ground_y + BASE_H * scale + 14.0
    }

    /// Launches a real physical parabolic snowball from `(ox, oy)` toward `(tx, ty)` and tracks incoming impact/dodge.
    fn launch_incoming_snowball(&mut self, ox: f32, oy: f32, tx: f32, ty: f32, ev: &mut SantaEvents) {
        let dist = (tx - ox).hypot(ty - oy).max(60.0);
        let t_flight = (dist / 1350.0).clamp(0.32, 0.72);
        let vx = ((tx - ox) / t_flight).clamp(-1800.0, 1800.0);
        let vy = ((ty - oy + 0.5 * 2500.0 * t_flight * t_flight) / t_flight).clamp(-600.0, 2200.0);
        ev.snowball = Some((ox, oy, vx, vy));
        ev.dirty = true;
        ev.lively = true;
        self.snowball_cooldown = 0.45;
        self.interaction_boost = 0.8;
        let will_dodge = self.next_f32() < 0.55;
        self.incoming = Some(IncomingSnowball {
            elapsed: 0.0,
            impact_time: t_flight,
            origin_x: ox,
            origin_y: oy,
            will_dodge,
            reacted: false,
        });
    }

    /// Steps an incoming user-thrown snowball on the dock: mid-air agile dodge or comical splat + revenge throw!
    fn step_incoming_dock(&mut self, dt: f32, ground_y: f32, ev: &mut SantaEvents) {
        if let Some(mut inc) = self.incoming {
            inc.elapsed += dt;
            ev.dirty = true;
            ev.lively = true;
            let rem = inc.impact_time - inc.elapsed;
            if inc.will_dodge && !inc.reacted && rem <= 0.19 {
                inc.reacted = true;
                let away = if (self.x - inc.origin_x).abs() > 10.0 {
                    (self.x - inc.origin_x).signum()
                } else if self.next_f32() < 0.5 {
                    1.0
                } else {
                    -1.0
                };
                self.dir = -away;
                let do_flip = self.next_f32() < 0.55;
                self.action = Action::Jump {
                    elapsed: 0.0,
                    crouch: 0.05,
                    air: if do_flip { 0.58 } else { 0.46 },
                    land: 0.14,
                    height: if do_flip { 72.0 } else { 58.0 },
                    vx: away * self.range(55.0, 95.0),
                    flip: do_flip,
                    wave: false,
                    landed: false,
                };
                let fr = if self.next_f32() < 0.55 { SP_WHEEE } else { SP_HOHO_BOLD };
                self.say(fr, 2.1, false, true);
                self.pending_revenge = Some((inc.origin_x, inc.origin_y, 0.85));
            }
            if inc.elapsed >= inc.impact_time {
                self.incoming = None;
                if !inc.reacted {
                    // Direct fluffy snowball splat!
                    ev.splash = Some((self.x, 1.6));
                    ev.trail = Some((self.x, ground_y + 42.0, 1.25));
                    self.dir = if inc.origin_x >= self.x { 1.0 } else { -1.0 };
                    self.action = Action::Surprised { elapsed: 0.0, duration: 1.05 };
                    let fr = if self.next_f32() < 0.55 { SP_OOPS } else { SP_BRRR };
                    self.say(fr, 2.2, false, true);
                    self.pending_revenge = Some((inc.origin_x, inc.origin_y, 1.08));
                }
            } else {
                self.incoming = Some(inc);
            }
        }

        if let Some((rx, ry, delay)) = self.pending_revenge {
            let next_delay = delay - dt;
            if next_delay <= 0.0 {
                if self.parachute.is_none() && !matches!(self.action, Action::Jump { .. } | Action::Firework { .. }) {
                    self.pending_revenge = None;
                    self.dir = if rx >= self.x { 1.0 } else { -1.0 };
                    // Start halfway through wind-up so Santa's counter-throw feels crisp and snappy!
                    self.action = Action::Snowball { elapsed: 0.65, duration: 2.75, thrown: false, target_x: rx, target_y: ry };
                    ev.dirty = true;
                    ev.lively = true;
                } else {
                    self.pending_revenge = Some((rx, ry, 0.05));
                }
            } else {
                self.pending_revenge = Some((rx, ry, next_delay));
            }
        }
    }

    /// Handles click, double-click (firework/sleigh), cursor pet/scratch, and incoming snowball throws on the dock.
    /// Returns `true` if a double-click requested an immediate reindeer sleigh trip up to the top menu bar.
    #[allow(clippy::too_many_arguments)]
    fn handle_dock_interactions(
        &mut self,
        dt: f32,
        ground_y: f32,
        view_w: f32,
        view_h: f32,
        has_menu_bar: bool,
        cursor: Option<(f32, f32)>,
        input: SantaInput,
        ev: &mut SantaEvents,
    ) -> bool {
        let mut summon_sleigh = false;
        let Some((cx, cy)) = cursor else {
            self.pet_timer = (self.pet_timer - dt).max(0.0);
            if self.pet_timer <= 0.0 {
                self.pet_flips = 0;
                self.pet_dir = 0.0;
            }
            return false;
        };

        let on_santa = self.hit_santa_dock(cx, cy, ground_y);

        // 1. Cursor "pet / scratch" gesture: 3 quick left-right rubs across Santa without clicking!
        if on_santa {
            let dx = cx - self.pet_prev_x;
            self.pet_prev_x = cx;
            if dx.abs() >= 5.0 {
                let d = dx.signum();
                if self.pet_dir != 0.0 && d != self.pet_dir {
                    self.pet_flips += 1;
                    self.pet_timer = 0.85;
                } else if self.pet_dir == 0.0 {
                    self.pet_timer = 0.85;
                }
                self.pet_dir = d;
            }
            if self.pet_flips >= 3
                && self.pet_cooldown <= 0.0
                && self.parachute.is_none()
                && !matches!(self.action, Action::Firework { .. })
            {
                self.pet_flips = 0;
                self.pet_dir = 0.0;
                self.pet_cooldown = 4.2;
                self.startle_cooldown = 2.6;
                self.interaction_boost = 1.2;
                ev.trail = Some((self.x, ground_y + 52.0, 1.15));
                ev.dirty = true;
                ev.lively = true;
                let fr = if self.next_f32() < 0.6 { SP_HOHO_BOLD } else { SP_NICE };
                self.say(fr, 2.3, false, true);
                self.action = match self.next_u32() % 3 {
                    0 => Action::Wiggle { elapsed: 0.0, duration: 2.6, last_beat: -1 },
                    1 => Action::Hopak { elapsed: 0.0, duration: 3.4, last_beat: -1 },
                    _ => Action::Disco { elapsed: 0.0, duration: 3.4, last_beat: -1 },
                };
            }
        } else {
            self.pet_timer = (self.pet_timer - dt).max(0.0);
            if self.pet_timer <= 0.0 {
                self.pet_flips = 0;
                self.pet_dir = 0.0;
            }
            self.pet_prev_x = cx;
        }

        // 2. Click & Double-Click directly on Santa!
        if input.left_clicked && on_santa {
            let is_double = (self.clock_s - self.last_click_at) <= 0.42;
            self.last_click_at = self.clock_s;
            self.startle_cooldown = 2.2;
            self.interaction_boost = 1.2;
            ev.dirty = true;
            ev.lively = true;

            if is_double && self.parachute.is_none() && self.exit_sleigh.is_none() {
                // Double-click alternates an immediate Firework & Sparkler Show <-> Reindeer Sleigh Flight!
                self.last_click_at = -10.0;
                let launch_sleigh = self.dbl_click_next_sleigh && has_menu_bar;
                self.dbl_click_next_sleigh = !self.dbl_click_next_sleigh;
                if launch_sleigh {
                    let fr = if self.next_f32() < 0.55 { SP_LETS_GO } else { SP_YEEHAW };
                    self.say(fr, 2.2, false, true);
                    summon_sleigh = true;
                } else {
                    self.action = Action::Firework { elapsed: 0.0, duration: 5.4, rockets_fired: 0, said: false };
                }
            } else if let Action::BedNap { elapsed, duration, startled, .. } = &mut self.action
                && !*startled
            {
                *startled = true;
                *elapsed = 0.0;
                *duration = 0.92;
                ev.splash = Some((self.x, 1.25));
                self.say(SP_OOPS, 2.0, false, true);
            } else if self.parachute.is_none() && !matches!(self.action, Action::Firework { .. } | Action::SnowballRoll { .. }) {
                self.dir = if cx >= self.x { 1.0 } else { -1.0 };
                self.star_burst = 0.85;
                let pick = self.click_cycle % 5;
                self.click_cycle = self.click_cycle.wrapping_add(1);
                match pick {
                    0 => {
                        // Acrobatic 360 flip jump!
                        self.action = Action::Jump {
                            elapsed: 0.0,
                            crouch: 0.06,
                            air: 0.62,
                            land: 0.15,
                            height: 76.0,
                            vx: -self.dir * 32.0,
                            flip: true,
                            wave: false,
                            landed: false,
                        };
                        self.say(SP_WHEEE, 2.1, false, true);
                    }
                    1 if self.tuning.snowball_roll => {
                        // High-speed sprint -> giant snow-gathering snowball -> explosive pop!
                        self.action = self.start_snowball_roll(0, 175.0);
                    }
                    1 | 2 => {
                        // Instant funny dance!
                        self.action = if self.next_f32() < 0.5 {
                            Action::Hopak { elapsed: 0.0, duration: 3.6, last_beat: -1 }
                        } else {
                            Action::Breakdance { elapsed: 0.0, duration: 3.6, last_beat: -1, popped: false }
                        };
                        self.say(SP_DANCE, 2.2, false, true);
                    }
                    3 => {
                        // Playful snowball tossed right back toward cursor area!
                        let tx = (cx + self.dir * 120.0).clamp(80.0, view_w - 80.0);
                        let ty = (cy + 260.0).clamp(240.0, view_h - 100.0);
                        self.action = Action::Snowball { elapsed: 0.6, duration: 2.7, thrown: false, target_x: tx, target_y: ty };
                    }
                    _ => {
                        // Happy sparkle wiggle!
                        ev.trail = Some((self.x, ground_y + 48.0, 1.0));
                        self.action = Action::Wiggle { elapsed: 0.0, duration: 2.4, last_beat: -1 };
                        self.say(SP_HOHO_BOLD, 2.1, false, true);
                    }
                }
            }
        }

        // 3. Throw a physical snowball at Santa (Alt+Click anywhere, or Ctrl+Click on desktop/dock)!
        if input.throw_snowball
            && !on_santa
            && self.snowball_cooldown <= 0.0
            && self.incoming.is_none()
            && self.parachute.is_none()
            && (cx - self.x).hypot(cy - (ground_y + 38.0)) >= 56.0
        {
            self.launch_incoming_snowball(cx, cy, self.x, ground_y + 40.0, ev);
        }

        summon_sleigh
    }

    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        dt: f32,
        view_w: f32,
        view_h: f32,
        dock: Option<DockZone>,
        menu_bar: Option<MenuBarZone>,
        dock_hover: [f32; 4],
        cursor: Option<(f32, f32)>,
        local_hour: u32,
        music_playing: bool,
    ) -> SantaOutput {
        self.step_with_input(dt, view_w, view_h, dock, menu_bar, dock_hover, cursor, local_hour, music_playing, SantaInput::default())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step_with_input(
        &mut self,
        dt: f32,
        view_w: f32,
        view_h: f32,
        dock: Option<DockZone>,
        menu_bar: Option<MenuBarZone>,
        dock_hover: [f32; 4],
        cursor: Option<(f32, f32)>,
        local_hour: u32,
        music_playing: bool,
        input: SantaInput,
    ) -> SantaOutput {
        let mut out = SantaOutput::default();
        let real_dt = dt;
        let dt = (dt * self.tuning.speed.clamp(0.5, 1.6)).min(0.08);
        let dock_scale = self.tuning.scale.clamp(0.65, 1.50);
        self.clock_s += real_dt;
        self.startle_cooldown = (self.startle_cooldown - dt).max(0.0);
        self.wave_cooldown = (self.wave_cooldown - dt).max(0.0);
        self.speech_cooldown = (self.speech_cooldown - dt).max(0.0);
        self.music_react_cooldown = (self.music_react_cooldown - dt).max(0.0);
        self.pet_cooldown = (self.pet_cooldown - dt).max(0.0);
        self.snowball_cooldown = (self.snowball_cooldown - dt).max(0.0);
        self.interaction_boost = (self.interaction_boost - dt).max(0.0);
        if self.interaction_boost > 0.0 {
            out.events.lively = true;
        }
        let music_just_started = music_playing && !self.was_music_playing;
        self.was_music_playing = music_playing;

        if !self.initialized {
            if let Some(d) = dock {
                let (min_x, max_x) = inset_span(d.left, d.right, MARGIN);
                self.x = (min_x + (max_x - min_x) * 0.58).clamp(min_x, max_x);
                self.last_step_x = self.x;
                self.initialized = true;
            } else {
                return out;
            }
        }

        let exiting = self.step_exit_sleigh(dt, &mut out.events);
        out.sleigh = exiting;

        // Festive Jan 1 00:00 New Year fireworks barrage across the whole sky!
        if self.ny_barrage_left > 0 {
            self.ny_barrage_timer -= dt;
            out.events.dirty = true;
            out.events.lively = true;
            if self.ny_barrage_timer <= 0.0 {
                self.ny_barrage_left -= 1;
                self.ny_barrage_timer = self.range(0.35, 0.68);
                let rx = self.range(view_w * 0.12, view_w * 0.88);
                out.events.firework = Some((rx, dock.map_or(40.0, |d| d.top + 16.0)));
            }
        }

        // Step standalone mini-snowman buddy on the dock (stays alive even while Santa visits the top bar!)
        if let Some(d) = dock {
            out.buddy = self.step_buddy(dt, d, dock_hover, cursor, &mut out.events);
        }

        let dock_ref = dock.unwrap_or(DockZone { left: 220.0, right: (view_w - 220.0).max(400.0), top: 70.0 });
        let bar_ref = menu_bar.unwrap_or(MenuBarZone {
            left: view_w * 0.235,
            right: view_w * 0.435,
            bottom_y: view_h - 28.0,
            height: 28.0,
        });
        let bar_scale = (bar_ref.height * 0.94 / BASE_H).clamp(0.26, 0.40);
        let sleigh_bar_scale = 0.56_f32;
        let bar_sleigh_y = (view_h - SLEIGH_H * sleigh_bar_scale - 4.0).min(bar_ref.bottom_y - 16.0);

        match self.journey {
            Journey::OnDock { mut stay, next_trip } => {
                let Some(d) = dock else {
                    self.prev_arch_lift = 0.0;
                    return out;
                };
                out.events.dirty = true;
                let (min_x, max_x) = inset_span(d.left, d.right, MARGIN);
                self.x = self.x.clamp(min_x, max_x);

                // Step active rare Parachute Drop if running!
                if self.parachute.is_some() {
                    let (p_sleigh, p_prop, _caught) = self.step_parachute(dt, view_w, d, &mut out.events);
                    if p_sleigh.is_some() {
                        out.sleigh = p_sleigh;
                    }
                    out.prop = p_prop;
                }

                // Hover magnification wave height & slope under Santa
                let (arch_lift, wave_slope) = dock_wave(self.x, dock_hover);
                let wave_vel = if real_dt > 0.0005 { (arch_lift - self.prev_arch_lift) / real_dt } else { 0.0 };
                self.prev_arch_lift = arch_lift;
                let ground_y = d.top + arch_lift;

                let wave_hit = (arch_lift > 6.5 && wave_vel > 22.0) || (arch_lift > 15.0 && wave_vel > 2.0);
                let cursor_near = cursor.is_some_and(|(cx, cy)| (cx - self.x).abs() < 68.0 && cy >= ground_y - 12.0 && cy <= ground_y + 84.0);

                // Process click, double-click (firework/sleigh), pet/scratch, and user-thrown snowballs!
                let summon_sleigh_now =
                    self.handle_dock_interactions(real_dt, ground_y, view_w, view_h, self.tuning.sleigh_flights && menu_bar.is_some(), cursor, input, &mut out.events);
                self.step_incoming_dock(dt, ground_y, &mut out.events);

                // Instant joyful reaction when user starts playing music!
                if music_just_started
                    && self.music_react_cooldown <= 0.0
                    && self.parachute.is_none()
                    && matches!(self.action, Action::Idle { .. } | Action::Walk { .. })
                {
                    self.music_react_cooldown = 25.0;
                    self.dock_bag.clear(); // Refresh bag immediately with music-boosted weights!
                    self.action = Action::MusicVibe { elapsed: 0.0, duration: self.range(7.5, 11.0), last_beat: -1, said: false };
                }

                // Interactive scene reactions to cursor or hover wave!
                if let Action::BedNap { elapsed, duration, startled, .. } = &mut self.action
                    && !*startled
                    && *elapsed > 0.45
                    && (cursor_near || wave_hit)
                {
                    *startled = true;
                    *elapsed = 0.0;
                    *duration = 0.92;
                    self.startle_cooldown = 2.4;
                    out.events.splash = Some((self.x, 1.2));
                    self.say(SP_OOPS, 1.9, false, true);
                } else if let Action::Gamer { elapsed, duration, busted, .. } = &mut self.action
                    && !*busted
                    && *elapsed > 0.45
                    && (cursor_near || wave_hit)
                {
                    *busted = true;
                    *elapsed = 0.0;
                    *duration = 1.75;
                    self.startle_cooldown = 2.4;
                    let fr = if self.next_f32() < 0.5 { SP_OOPS } else { SP_HOHO };
                    self.say(fr, 1.9, false, true);
                } else if self.wave_cooldown <= 0.0
                    && wave_hit
                    && !matches!(self.action, Action::Jump { .. } | Action::BedNap { .. } | Action::Firework { .. } | Action::SnowballRoll { .. })
                {
                    self.wave_cooldown = 1.15;
                    self.startle_cooldown = 1.6;
                    let away = if (self.x - dock_hover[0]).abs() > 8.0 { (self.x - dock_hover[0]).signum() } else { self.dir };
                    self.dir = away;
                    let do_flip = wave_vel > 70.0 || self.next_f32() < 0.42;
                    let jump_h = if do_flip { self.range(64.0, 78.0) } else { self.range(52.0, 64.0) };
                    self.action = Action::Jump {
                        elapsed: 0.0,
                        crouch: 0.07,
                        air: if do_flip { 0.64 } else { 0.52 },
                        land: 0.16,
                        height: jump_h,
                        vx: away * self.range(24.0, 52.0),
                        flip: do_flip,
                        wave: true,
                        landed: false,
                    };
                    if self.speech.is_none() && self.next_f32() < 0.72 {
                        let fr = if self.next_f32() < 0.50 { SP_HOHO_BOLD } else { SP_WHEEE };
                        self.say(fr, 2.2, false, true);
                    }
                } else if self.startle_cooldown <= 0.0
                    && matches!(self.action, Action::Idle { .. } | Action::Walk { .. })
                    && self.parachute.is_none()
                    && let Some((cx, cy)) = cursor
                    && (cx - self.x).abs() < 54.0
                    && cy >= ground_y - 12.0
                    && cy <= ground_y + 80.0
                {
                    self.startle_cooldown = 2.8;
                    self.dir = if cx >= self.x { 1.0 } else { -1.0 };
                    let do_flip = self.next_f32() < 0.4;
                    self.action = Action::Jump {
                        elapsed: 0.0,
                        crouch: 0.08,
                        air: if do_flip { 0.62 } else { 0.46 },
                        land: 0.15,
                        height: if do_flip { 62.0 } else { 46.0 },
                        vx: -self.dir * 20.0,
                        flip: do_flip,
                        wave: false,
                        landed: false,
                    };
                    if self.speech.is_none() && self.next_f32() < 0.70 {
                        let fr = if self.next_f32() < 0.60 { SP_HOHO_BOLD } else { SP_WHEEE };
                        self.say(fr, 2.1, false, true);
                    }
                }

                let (draw, is_scene, snowball_draw) = self.step_grounded_action(
                    dt,
                    min_x,
                    max_x,
                    ground_y,
                    dock_scale,
                    arch_lift,
                    wave_slope,
                    false,
                    local_hour,
                    music_playing,
                    cursor,
                    view_w,
                    view_h,
                    &mut out.events,
                );
                if let Some(d) = draw {
                    if is_scene {
                        out.scene = Some(d);
                    } else {
                        out.santa = Some(d);
                    }
                }
                out.snowball = snowball_draw;
                let (ax, mut ay, mut ah) = draw.map_or((self.x, ground_y, BASE_H), |d| (d.x, d.y, d.height));
                if let Some(sb) = snowball_draw {
                    ay += (sb.y - ay) * sb.opacity;
                    ah += (sb.diameter.max(BASE_H * dock_scale) - ah) * sb.opacity;
                }
                out.aura = self.step_aura(dt, ax, ay, ah, false);

                if self.speech.is_none() && self.speech_cooldown <= 0.0 && matches!(self.action, Action::Idle { .. } | Action::Walk { .. }) {
                    self.say_random_chill(false);
                }

                // Rare "wow" events every ~5-8 minutes (Parachute Gift Drop <-> Firework & Sparkler Show)!
                self.rare_timer -= dt;
                if self.rare_timer <= 0.0
                    && self.parachute.is_none()
                    && self.exit_sleigh.is_none()
                    && arch_lift < 2.0
                    && matches!(self.action, Action::Idle { .. } | Action::Walk { .. } | Action::Wave { .. })
                {
                    self.rare_timer = self.range(300.0, 480.0);
                    if self.tuning.sleigh_flights && self.next_rare_is_parachute {
                        self.next_rare_is_parachute = false;
                        let dir = if self.next_f32() < 0.5 { 1.0 } else { -1.0 };
                        let drop_x = self.range(min_x + 80.0, (max_x - 80.0).max(min_x + 80.0));
                        self.parachute = Some(ParachuteEvent {
                            sleigh_t: 0.0,
                            sleigh_dur: 3.4,
                            sleigh_dir: dir,
                            sleigh_y: (view_h * 0.80).min(bar_sleigh_y - 30.0),
                            drop_x,
                            dropped: false,
                            gift_y: view_h * 0.80,
                            gift_vy: 0.0,
                            sway_t: 0.0,
                        });
                    } else {
                        self.next_rare_is_parachute = true;
                        self.action = Action::Firework { elapsed: 0.0, duration: 5.4, rockets_fired: 0, said: false };
                    }
                }

                stay += dt;
                // Much rarer, unhurried reindeer flights up to the top menu bar (~3.5-6 min between trips),
                // or immediately on double-click summon!
                if summon_sleigh_now && menu_bar.is_some() && self.exit_sleigh.is_none() && self.parachute.is_none() {
                    self.incoming = None;
                    self.pending_revenge = None;
                    self.journey = Journey::CallSleighUp { elapsed: 0.0 };
                } else if stay >= next_trip
                    && self.tuning.sleigh_flights
                    && menu_bar.is_some()
                    && self.exit_sleigh.is_none()
                    && self.parachute.is_none()
                    && self.incoming.is_none()
                    && self.pending_revenge.is_none()
                    && arch_lift < 2.0
                    && matches!(self.action, Action::Idle { .. } | Action::Walk { .. } | Action::Wave { .. })
                {
                    let fr = if self.next_f32() < 0.55 { SP_HOHO } else { SP_LETS_GO };
                    self.say(fr, 2.2, false, true);
                    self.journey = Journey::CallSleighUp { elapsed: 0.0 };
                } else {
                    self.journey = Journey::OnDock { stay, next_trip };
                }
            }

            Journey::CallSleighUp { mut elapsed } => {
                let Some(d) = dock else {
                    self.journey = Journey::OnDock { stay: 0.0, next_trip: 180.0 };
                    return out;
                };
                elapsed += dt;
                out.events.dirty = true;
                out.events.lively = true;
                out.events.ground_x = Some(self.x);
                let from_left = self.x > (d.left + d.right) * 0.5;
                self.dir = if from_left { -1.0 } else { 1.0 };
                let bob = (elapsed * 9.0).sin().abs() * 7.0;
                out.santa = Some(SpriteDraw {
                    x: self.x,
                    y: d.top - 3.0 + bob,
                    width: BASE_W * dock_scale,
                    height: BASE_H * dock_scale,
                    angle: (elapsed * 9.0).sin() * 0.09,
                    frame: F_WAVE,
                    flip_x: self.dir < 0.0,
                });
                if elapsed >= 1.25 {
                    let fly_dir = if from_left { 1.0 } else { -1.0 };
                    let (lo, hi) = inset_span(d.left, d.right, 120.0);
                    let land_x = (self.x + fly_dir * 42.0).clamp(lo, hi);
                    let start_x = if from_left { -140.0 } else { view_w + 140.0 };
                    let start_y = (d.top + 480.0).min(view_h * 0.55);
                    let p0 = (start_x, start_y);
                    let p1 = (start_x + fly_dir * 440.0, start_y - 40.0);
                    let p2 = (land_x - fly_dir * 280.0, d.top + 110.0);
                    let p3 = (land_x, d.top - 2.0);
                    self.journey = Journey::SleighArriveDock { elapsed: 0.0, dur: 2.0, p0, p1, p2, p3, dir: fly_dir };
                } else {
                    self.journey = Journey::CallSleighUp { elapsed };
                }
            }

            Journey::SleighArriveDock { mut elapsed, dur, p0, p1, p2, p3, dir } => {
                elapsed += dt;
                out.events.dirty = true;
                out.events.lively = true;
                let u = (elapsed / dur).clamp(0.0, 1.0);
                let su = smoothstep01(u);
                let ((sx, sy), (vx, vy)) = cubic(p0, p1, p2, p3, su);
                let level = 1.0 - smoothstep01((u - 0.78) / 0.22);
                let bank = (vy.atan2(vx.abs().max(1.0)) * dir * level).clamp(-0.38, 0.38);
                let frame = if u > 0.92 { SF_EMPTY_STAND } else { SF_EMPTY_G0 + ((elapsed * 11.0) as u32 % 3) };
                out.sleigh = Some(Self::make_sleigh_draw(sx, sy, 1.0, bank, frame, dir));
                out.events.ground_x = Some(self.x);
                out.santa = Some(SpriteDraw {
                    x: self.x,
                    y: dock_ref.top - 3.0 + (elapsed * 10.0).sin().abs() * 5.0,
                    width: BASE_W * dock_scale,
                    height: BASE_H * dock_scale,
                    angle: 0.0,
                    frame: F_WAVE,
                    flip_x: sx < self.x,
                });
                self.trail_acc += dt;
                if u < 0.9 && self.trail_acc >= 0.06 {
                    self.trail_acc = 0.0;
                    out.events.trail = Some((sx - dir * 75.0, sy + 18.0, 0.55));
                }
                if elapsed >= dur {
                    out.events.splash = Some((p3.0, 1.25));
                    self.journey = Journey::BoardDock { elapsed: 0.0, dur: 0.48, sleigh_x: p3.0, dir, start_x: self.x };
                } else {
                    self.journey = Journey::SleighArriveDock { elapsed, dur, p0, p1, p2, p3, dir };
                }
            }

            Journey::BoardDock { mut elapsed, dur, sleigh_x, dir, start_x } => {
                elapsed += dt;
                out.events.dirty = true;
                out.events.lively = true;
                let u = (elapsed / dur).clamp(0.0, 1.0);
                let seat_x = sleigh_x - dir * 64.0;
                let cur_x = start_x + (seat_x - start_x) * smoothstep01(u);
                let hop_y = 4.0 * u * (1.0 - u) * 44.0 + u * 16.0;
                let shrink = dock_scale + (0.58 - dock_scale) * smoothstep01((u - 0.5) * 2.0);
                out.sleigh = Some(Self::make_sleigh_draw(sleigh_x, dock_ref.top - 2.0, 1.0, 0.0, SF_EMPTY_STAND, dir));
                out.santa = Some(SpriteDraw {
                    x: cur_x,
                    y: dock_ref.top - 3.0 + hop_y,
                    width: BASE_W * shrink,
                    height: BASE_H * shrink,
                    angle: (u * PI).sin() * 0.2 * dir,
                    frame: F_JUMP,
                    flip_x: dir < 0.0,
                });
                if elapsed >= dur {
                    self.x = seat_x;
                    self.dir = dir;
                    self.journey = Journey::ReadyTakeoffDock { elapsed: 0.0, sleigh_x, dir };
                } else {
                    self.journey = Journey::BoardDock { elapsed, dur, sleigh_x, dir, start_x };
                }
            }

            Journey::ReadyTakeoffDock { mut elapsed, sleigh_x, dir } => {
                elapsed += dt;
                out.events.dirty = true;
                out.events.lively = true;
                let rear = (elapsed / 0.36).clamp(0.0, 1.0) * 0.14 * dir;
                out.sleigh = Some(Self::make_sleigh_draw(sleigh_x, dock_ref.top - 2.0, 1.0, rear, SF_SANTA_STAND, dir));
                if elapsed >= 0.36 {
                    let target_x = self.range(bar_ref.left + 40.0, (bar_ref.right - 40.0).max(bar_ref.left + 40.0));
                    let p0 = (sleigh_x, dock_ref.top);
                    let p1 = ((sleigh_x + dir * 640.0).clamp(160.0, view_w - 160.0), view_h * 0.34);
                    let mid_x = if dir > 0.0 { view_w * 0.82 } else { view_w * 0.18 };
                    let p2 = (mid_x, view_h * 0.84);
                    let p3 = (target_x, bar_sleigh_y);
                    out.events.splash = Some((sleigh_x, 1.35));
                    let r = self.next_f32();
                    let fr = if r < 0.55 { SP_HOHO_BOLD } else if r < 0.82 { SP_WHEEE } else { SP_YEEHAW };
                    self.say(fr, 2.4, false, true);
                    self.journey = Journey::FlyToBar { elapsed: 0.0, dur: 3.1, p0, p1, p2, p3, target_x };
                } else {
                    self.journey = Journey::ReadyTakeoffDock { elapsed, sleigh_x, dir };
                }
            }

            Journey::FlyToBar { mut elapsed, dur, p0, p1, p2, p3, target_x } => {
                elapsed += dt;
                out.events.dirty = true;
                out.events.lively = true;
                let u = (elapsed / dur).clamp(0.0, 1.0);
                let su = smoothstep01(u);
                let ((sx, sy), (vx, vy)) = cubic(p0, p1, p2, p3, su);
                let dir = if vx.abs() > 2.0 { vx.signum() } else { self.dir };
                self.dir = dir;
                let level = 1.0 - smoothstep01((u - 0.82) / 0.18);
                let bank = (vy.atan2(vx.abs().max(1.0)) * dir * level).clamp(-0.44, 0.44);
                let scale = 1.0 + (sleigh_bar_scale - 1.0) * smoothstep01((u - 0.35) / 0.65);
                let frame = SF_SANTA_G0 + ((elapsed * 12.5) as u32 % 3);
                out.sleigh = Some(Self::make_sleigh_draw(sx, sy, scale, bank, frame, dir));
                self.trail_acc += dt;
                if self.trail_acc >= 0.045 {
                    self.trail_acc = 0.0;
                    out.events.trail = Some((sx - dir * 72.0 * scale, sy + 16.0 * scale, 0.72 * scale));
                }
                if elapsed >= dur {
                    self.x = target_x;
                    self.journey = Journey::AlightBar { elapsed: 0.0, dur: 0.34, sleigh_x: target_x, dir, land_x: target_x };
                } else {
                    self.journey = Journey::FlyToBar { elapsed, dur, p0, p1, p2, p3, target_x };
                }
            }

            Journey::AlightBar { mut elapsed, dur, sleigh_x, dir, land_x } => {
                elapsed += dt;
                out.events.dirty = true;
                out.events.lively = true;
                let u = (elapsed / dur).clamp(0.0, 1.0);
                let su = smoothstep01(u);
                let seat_x = sleigh_x - dir * 64.0 * sleigh_bar_scale;
                let cur_x = seat_x + (land_x - seat_x) * su;
                let start_y = bar_sleigh_y + 8.0;
                let end_y = bar_ref.bottom_y - 1.0;
                let cur_y = start_y + (end_y - start_y) * su + 4.0 * u * (1.0 - u) * 10.0;
                out.sleigh = Some(Self::make_sleigh_draw(sleigh_x, bar_sleigh_y, sleigh_bar_scale, 0.0, SF_EMPTY_STAND, dir));
                out.santa = Some(SpriteDraw {
                    x: cur_x,
                    y: cur_y,
                    width: BASE_W * bar_scale,
                    height: BASE_H * bar_scale,
                    angle: 0.0,
                    frame: F_JUMP,
                    flip_x: dir < 0.0,
                });
                if elapsed >= dur {
                    self.x = land_x;
                    self.action = Action::Wave { elapsed: 0.0, duration: 2.0 };
                    let end_x = if dir > 0.0 { view_w + 180.0 } else { -180.0 };
                    self.exit_sleigh = Some(ExitSleigh {
                        elapsed: 0.0,
                        dur: 1.6,
                        p0: (sleigh_x, bar_sleigh_y),
                        p1: (sleigh_x + dir * 260.0, bar_sleigh_y - 42.0),
                        p2: (sleigh_x + dir * 680.0, bar_sleigh_y - 18.0),
                        p3: (end_x, (view_h - 60.0).max(bar_sleigh_y)),
                        scale: sleigh_bar_scale,
                    });
                    // Unhurried, cozy stay up on the top menu bar (~42-75 s)!
                    let stay_dur = self.range(42.0, 75.0);
                    self.speech = None;
                    self.speech_cooldown = self.range(3.0, 5.5);
                    self.journey = Journey::OnBar { stay: 0.0, stay_dur, pokes: 0 };
                } else {
                    self.journey = Journey::AlightBar { elapsed, dur, sleigh_x, dir, land_x };
                }
            }

            Journey::OnBar { mut stay, stay_dur, mut pokes } => {
                if let Some(bar) = menu_bar {
                    out.events.dirty = true;
                    let min_x = bar.left + 16.0;
                    let max_x = (bar.right - 16.0).max(min_x);
                    self.x = self.x.clamp(min_x, max_x);
                    if let Some((cx, cy)) = cursor {
                        let on_bar_santa = (cx - self.x).abs() < 28.0 && cy >= bar.bottom_y - 10.0;
                        if input.left_clicked && on_bar_santa {
                            let is_double = (self.clock_s - self.last_click_at) <= 0.42;
                            self.last_click_at = self.clock_s;
                            self.interaction_boost = 0.9;
                            out.events.lively = true;
                            if is_double {
                                pokes = 2; // Summons reindeer sleigh right back down to the dock!
                            } else {
                                pokes += 1;
                                self.action = Action::Jump {
                                    elapsed: 0.0,
                                    crouch: 0.05,
                                    air: 0.44,
                                    land: 0.10,
                                    height: 15.0,
                                    vx: 0.0,
                                    flip: true,
                                    wave: false,
                                    landed: false,
                                };
                                self.say(SP_TOP_HOHO_BOLD, 1.9, true, true);
                            }
                        } else if input.throw_snowball && !on_bar_santa && self.snowball_cooldown <= 0.0 {
                            self.launch_incoming_snowball(cx, cy, self.x, bar.bottom_y + 10.0, &mut out.events);
                            pokes += 1;
                        } else if self.startle_cooldown <= 0.0 && on_bar_santa {
                            self.startle_cooldown = 1.4;
                            pokes += 1;
                            self.action = Action::Jump {
                                elapsed: 0.0,
                                crouch: 0.06,
                                air: 0.36,
                                land: 0.10,
                                height: 12.0,
                                vx: 0.0,
                                flip: false,
                                wave: false,
                                landed: false,
                            };
                            self.say(SP_TOP_HOHO_BOLD, 1.9, true, true);
                        }
                    }
                    if let Some(mut inc) = self.incoming {
                        inc.elapsed += dt;
                        out.events.lively = true;
                        if inc.elapsed >= inc.impact_time {
                            self.incoming = None;
                            out.events.trail = Some((self.x, bar.bottom_y + 10.0, 0.9));
                            self.say(SP_TOP_HOHO_BOLD, 1.8, true, true);
                        } else {
                            self.incoming = Some(inc);
                        }
                    }
                    let (draw, _, _) = self.step_grounded_action(
                        dt,
                        min_x,
                        max_x,
                        bar.bottom_y,
                        bar_scale,
                        0.0,
                        0.0,
                        true,
                        local_hour,
                        music_playing,
                        cursor,
                        view_w,
                        view_h,
                        &mut out.events,
                    );
                    out.santa = draw;
                    if self.speech.is_none() && self.speech_cooldown <= 0.0 {
                        self.say_random_chill(true);
                    }
                    stay += dt;
                    if (stay >= stay_dur || pokes >= 2) && dock.is_some() && self.exit_sleigh.is_none() {
                        let fr = if self.next_f32() < 0.55 { SP_TOP_HOHO } else { SP_TOP_LETS_GO };
                        self.say(fr, 1.9, true, true);
                        self.journey = Journey::CallSleighDown { elapsed: 0.0 };
                    } else {
                        self.journey = Journey::OnBar { stay, stay_dur, pokes };
                    }
                } else if dock.is_some() && self.exit_sleigh.is_none() {
                    let from_left = self.x > view_w * 0.5;
                    let dir = if from_left { 1.0 } else { -1.0 };
                    let start_x = if from_left { -120.0 } else { view_w + 120.0 };
                    let target_x = self.range(dock_ref.left + 140.0, (dock_ref.right - 140.0).max(dock_ref.left + 140.0));
                    let p0 = (start_x, view_h - 40.0);
                    let p1 = (start_x + dir * 500.0, view_h * 0.72);
                    let p2 = (target_x - dir * 360.0, view_h * 0.28);
                    let p3 = (target_x, dock_ref.top - 2.0);
                    self.journey = Journey::FlyToDock { elapsed: 0.0, dur: 2.6, p0, p1, p2, p3, target_x };
                }
            }

            Journey::CallSleighDown { mut elapsed } => {
                elapsed += dt;
                out.events.dirty = true;
                out.events.lively = true;
                let from_left = self.x > (bar_ref.left + bar_ref.right) * 0.5;
                self.dir = if from_left { -1.0 } else { 1.0 };
                out.santa = Some(SpriteDraw {
                    x: self.x,
                    y: bar_ref.bottom_y - 1.0 + (elapsed * 10.0).sin().abs() * 3.0,
                    width: BASE_W * bar_scale,
                    height: BASE_H * bar_scale,
                    angle: (elapsed * 10.0).sin() * 0.08,
                    frame: F_WAVE,
                    flip_x: self.dir < 0.0,
                });
                if elapsed >= 0.85 {
                    let fly_dir = if from_left { 1.0 } else { -1.0 };
                    let start_x = if from_left { -120.0 } else { view_w + 120.0 };
                    let land_x = self.x + fly_dir * 26.0;
                    let p0 = (start_x, bar_sleigh_y - 46.0);
                    let p1 = (start_x + fly_dir * 280.0, bar_sleigh_y - 62.0);
                    let p2 = (land_x - fly_dir * 180.0, bar_sleigh_y - 14.0);
                    let p3 = (land_x, bar_sleigh_y);
                    self.journey = Journey::SleighArriveBar { elapsed: 0.0, dur: 1.5, p0, p1, p2, p3, dir: fly_dir };
                } else {
                    self.journey = Journey::CallSleighDown { elapsed };
                }
            }

            Journey::SleighArriveBar { mut elapsed, dur, p0, p1, p2, p3, dir } => {
                elapsed += dt;
                out.events.dirty = true;
                out.events.lively = true;
                let u = (elapsed / dur).clamp(0.0, 1.0);
                let su = smoothstep01(u);
                let ((sx, sy), (vx, vy)) = cubic(p0, p1, p2, p3, su);
                let level = 1.0 - smoothstep01((u - 0.8) / 0.2);
                let bank = (vy.atan2(vx.abs().max(1.0)) * dir * level).clamp(-0.32, 0.32);
                let frame = if u > 0.92 { SF_EMPTY_STAND } else { SF_EMPTY_G0 + ((elapsed * 11.0) as u32 % 3) };
                out.sleigh = Some(Self::make_sleigh_draw(sx, sy, sleigh_bar_scale, bank, frame, dir));
                out.santa = Some(SpriteDraw {
                    x: self.x,
                    y: bar_ref.bottom_y - 1.0,
                    width: BASE_W * bar_scale,
                    height: BASE_H * bar_scale,
                    angle: 0.0,
                    frame: F_WAVE,
                    flip_x: sx < self.x,
                });
                self.trail_acc += dt;
                if u < 0.9 && self.trail_acc >= 0.07 {
                    self.trail_acc = 0.0;
                    out.events.trail = Some((sx - dir * 42.0, sy + 8.0, 0.38));
                }
                if elapsed >= dur {
                    self.journey = Journey::BoardBar { elapsed: 0.0, dur: 0.34, sleigh_x: p3.0, dir, start_x: self.x };
                } else {
                    self.journey = Journey::SleighArriveBar { elapsed, dur, p0, p1, p2, p3, dir };
                }
            }

            Journey::BoardBar { mut elapsed, dur, sleigh_x, dir, start_x } => {
                elapsed += dt;
                out.events.dirty = true;
                out.events.lively = true;
                let u = (elapsed / dur).clamp(0.0, 1.0);
                let su = smoothstep01(u);
                let seat_x = sleigh_x - dir * 64.0 * sleigh_bar_scale;
                let cur_x = start_x + (seat_x - start_x) * su;
                let start_y = bar_ref.bottom_y - 1.0;
                let end_y = bar_sleigh_y + 8.0;
                let cur_y = start_y + (end_y - start_y) * su + 4.0 * u * (1.0 - u) * 10.0;
                out.sleigh = Some(Self::make_sleigh_draw(sleigh_x, bar_sleigh_y, sleigh_bar_scale, 0.0, SF_EMPTY_STAND, dir));
                out.santa = Some(SpriteDraw {
                    x: cur_x,
                    y: cur_y,
                    width: BASE_W * bar_scale,
                    height: BASE_H * bar_scale,
                    angle: 0.0,
                    frame: F_JUMP,
                    flip_x: dir < 0.0,
                });
                if elapsed >= dur {
                    let (lo, hi) = inset_span(dock_ref.left, dock_ref.right, 160.0);
                    let target_x = self.range(lo, hi);
                    let p0 = (sleigh_x, bar_sleigh_y);
                    let p1 = ((sleigh_x + dir * 680.0).clamp(160.0, view_w - 160.0), view_h * 0.78);
                    let mid_x = if dir > 0.0 { view_w * 0.22 } else { view_w * 0.78 };
                    let p2 = (mid_x, view_h * 0.30);
                    let p3 = (target_x, dock_ref.top - 2.0);
                    let r = self.next_f32();
                    let fr = if r < 0.55 { SP_HOHO_BOLD } else if r < 0.80 { SP_WHEEE } else { SP_YEEHAW };
                    self.say(fr, 2.3, false, true);
                    self.journey = Journey::FlyToDock { elapsed: 0.0, dur: 2.9, p0, p1, p2, p3, target_x };
                } else {
                    self.journey = Journey::BoardBar { elapsed, dur, sleigh_x, dir, start_x };
                }
            }

            Journey::FlyToDock { mut elapsed, dur, p0, p1, p2, p3, target_x } => {
                elapsed += dt;
                out.events.dirty = true;
                out.events.lively = true;
                let u = (elapsed / dur).clamp(0.0, 1.0);
                let su = smoothstep01(u);
                let ((sx, sy), (vx, vy)) = cubic(p0, p1, p2, p3, su);
                let dir = if vx.abs() > 2.0 { vx.signum() } else { self.dir };
                self.dir = dir;
                let level = 1.0 - smoothstep01((u - 0.80) / 0.20);
                let bank = (vy.atan2(vx.abs().max(1.0)) * dir * level).clamp(-0.44, 0.44);
                let scale = sleigh_bar_scale + (1.0 - sleigh_bar_scale) * smoothstep01(u / 0.7);
                let frame = SF_SANTA_G0 + ((elapsed * 12.5) as u32 % 3);
                out.sleigh = Some(Self::make_sleigh_draw(sx, sy, scale, bank, frame, dir));
                self.trail_acc += dt;
                if self.trail_acc >= 0.045 {
                    self.trail_acc = 0.0;
                    out.events.trail = Some((sx - dir * 72.0 * scale, sy + 16.0 * scale, 0.72 * scale));
                }
                if elapsed >= dur {
                    out.events.splash = Some((p3.0, 1.45));
                    let (lo, hi) = inset_span(dock_ref.left, dock_ref.right, MARGIN);
                    let land_x = (target_x - dir * 64.0).clamp(lo, hi);
                    self.journey = Journey::AlightDock { elapsed: 0.0, dur: 0.46, sleigh_x: p3.0, dir, land_x };
                } else {
                    self.journey = Journey::FlyToDock { elapsed, dur, p0, p1, p2, p3, target_x };
                }
            }

            Journey::AlightDock { mut elapsed, dur, sleigh_x, dir, land_x } => {
                elapsed += dt;
                out.events.dirty = true;
                out.events.lively = true;
                let u = (elapsed / dur).clamp(0.0, 1.0);
                let seat_x = sleigh_x - dir * 64.0;
                let cur_x = seat_x + (land_x - seat_x) * smoothstep01(u);
                let hop_y = 4.0 * u * (1.0 - u) * 44.0 + (1.0 - u) * 14.0;
                let grow = 0.62 + (dock_scale - 0.62) * smoothstep01(u * 1.4);
                out.sleigh = Some(Self::make_sleigh_draw(sleigh_x, dock_ref.top - 2.0, 1.0, 0.0, SF_EMPTY_STAND, dir));
                out.santa = Some(SpriteDraw {
                    x: cur_x,
                    y: dock_ref.top - 3.0 + hop_y,
                    width: BASE_W * grow,
                    height: BASE_H * grow,
                    angle: 0.0,
                    frame: F_JUMP,
                    flip_x: dir < 0.0,
                });
                if elapsed >= dur {
                    self.x = land_x;
                    self.last_step_x = land_x;
                    out.events.splash = Some((land_x, 1.25));
                    out.events.push_step(land_x - 8.0, dir * 1.0);
                    out.events.push_step(land_x + 8.0, dir * 2.0);
                    let end_x = if dir > 0.0 { view_w + 200.0 } else { -200.0 };
                    self.exit_sleigh = Some(ExitSleigh {
                        elapsed: 0.0,
                        dur: 1.9,
                        p0: (sleigh_x, dock_ref.top - 2.0),
                        p1: (sleigh_x + dir * 320.0, dock_ref.top + 110.0),
                        p2: (sleigh_x + dir * 720.0, view_h * 0.48),
                        p3: (end_x, view_h * 0.78),
                        scale: 1.0,
                    });
                    self.action = Action::Wave { elapsed: 0.0, duration: 2.0 };
                    // Much rarer reindeer flights: 3.5 to 6 minutes between visits!
                    let next_trip = self.range(210.0, 360.0);
                    self.journey = Journey::OnDock { stay: 0.0, next_trip };
                } else {
                    self.journey = Journey::AlightDock { elapsed, dur, sleigh_x, dir, land_x };
                }
            }
        }

        out.speech = if self.tuning.speech_bubbles {
            self.step_speech(dt, view_w, view_h, bar_ref.bottom_y, out.santa, out.scene, out.sleigh, &mut out.events)
        } else {
            self.speech = None;
            None
        };
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_dock_and_disabled_actions_survive_clicks_and_resizing() {
        let mut santa = Santa::new(13);
        let dock = Some(DockZone { left: 140.0, right: 236.0, top: 72.0 });
        santa.set_tuning(MascotTuning {
            speed: 1.6, scale: 1.5, magic_aura: false, speech_bubbles: false,
            sleigh_flights: false, snowball_roll: false, ..Default::default()
        });
        santa.click_cycle = 1;
        santa.dbl_click_next_sleigh = true;
        let bar = Some(MenuBarZone { left: 500.0, right: 900.0, bottom_y: 1000.0, height: 28.0 });
        for i in 0..24 {
            let click = SantaInput { left_clicked: i == 0 || i == 21, ..Default::default() };
            let out = santa.step_with_input(1.0 / 60.0, 1920.0, 1080.0, dock, bar, [0.0; 4], Some((188.0, 180.0)), 12, false, click);
            assert!(out.speech.is_none() && out.aura.is_none() && out.snowball.is_none());
            assert!(matches!(santa.journey, Journey::OnDock { .. }));
            assert!(!matches!(santa.action, Action::SnowballRoll { .. }));
        }
        assert!(matches!(santa.action, Action::Firework { .. }));
        santa.set_tuning(MascotTuning::default());
        santa.action = santa.start_snowball_roll(1, 200.0);
        for _ in 0..30 {
            santa.step(0.016, 1920.0, 1080.0, dock, None, [0.0; 4], None, 12, false);
            assert_eq!(santa.x, 188.0);
        }
    }

    #[test]
    fn full_reindeer_round_trip_dock_to_menubar_and_back() {
        let mut s = Santa::new(42);
        let dock = Some(DockZone { left: 200.0, right: 2300.0, top: 70.0 });
        let bar = Some(MenuBarZone { left: 600.0, right: 1120.0, bottom_y: 1412.0, height: 28.0 });
        let mut saw_sleigh = false;
        let mut saw_fly_up = false;
        let mut saw_on_bar = false;
        let mut saw_fly_down = false;
        let mut saw_trail = false;
        let mut returned_to_dock = false;

        // 220 s covers relaxed ~95 s dock stay + flight + ~60 s bar chill + return flight!
        for _ in 0..13200 {
            let out = s.step(1.0 / 60.0, 2560.0, 1440.0, dock, bar, [0.0; 4], None, 15, false);
            if let Some(d) = out.santa {
                assert!(d.x.is_finite() && d.y.is_finite() && d.frame < FRAME_COUNT);
            }
            if let Some(sc) = out.scene {
                assert!(sc.x.is_finite() && sc.y.is_finite() && sc.frame < SCENES_FRAME_COUNT);
            }
            if let Some(sl) = out.sleigh {
                assert!(sl.x.is_finite() && sl.y.is_finite() && sl.frame < SLEIGH_FRAME_COUNT);
                saw_sleigh = true;
            }
            if let Some(sp) = out.speech {
                assert!(sp.x.is_finite() && sp.y.is_finite() && sp.frame < SPEECH_FRAME_COUNT && !sp.flip_x);
            }
            if out.events.trail.is_some() {
                saw_trail = true;
            }
            match s.journey {
                Journey::FlyToBar { .. } => saw_fly_up = true,
                Journey::OnBar { .. } => saw_on_bar = true,
                Journey::FlyToDock { .. } => saw_fly_down = true,
                Journey::OnDock { .. } if saw_fly_down => returned_to_dock = true,
                _ => {}
            }
        }
        assert!(saw_sleigh, "reindeer sleigh never appeared");
        assert!(saw_fly_up, "never flew up to top menu bar");
        assert!(saw_on_bar, "Santa never landed on top menu bar");
        assert!(saw_fly_down, "never flew back down to dock");
        assert!(returned_to_dock, "never completed round trip back to dock");
        assert!(saw_trail, "flying sleigh never emitted magic trail");
    }

    #[test]
    fn launches_high_when_hover_wave_reaches_santa() {
        let mut s = Santa::new(7);
        let dock = Some(DockZone { left: 200.0, right: 2300.0, top: 70.0 });
        let o0 = s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 14, false);
        let d0 = o0.santa.unwrap();
        let mut jumped = false;
        let mut peak_y = d0.y;
        for step in 0..45 {
            let hx = d0.x - 190.0 + step as f32 * 6.0;
            let out = s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [hx, 1.0, 28.0, 175.0], None, 14, false);
            if matches!(s.action, Action::Jump { wave: true, .. }) {
                jumped = true;
            }
            if let Some(d) = out.santa
                && d.y > peak_y
            {
                peak_y = d.y;
            }
        }
        assert!(jumped, "Santa must wave-jump when dock wave reaches him");
        assert!(peak_y > d0.y + 45.0, "expected big leap, peak={peak_y} base={}", d0.y);
    }

    #[test]
    fn shuffle_bag_cycles_all_12_scenes_walk_gaits_and_throws_snowball() {
        let mut s = Santa::new(123);
        let dock = Some(DockZone { left: 200.0, right: 2300.0, top: 70.0 });
        let mut seen = [false; 12];
        let mut gaits = [false; 3];
        let mut saw_snowball = false;
        for _ in 0..38000 {
            let out = s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], Some((1800.0, 700.0)), 23, false);
            if let Some(sc) = out.scene {
                assert!(sc.frame < SCENES_FRAME_COUNT);
            }
            if out.events.snowball.is_some() {
                saw_snowball = true;
            }
            match s.action {
                Action::Cookie { .. } => seen[0] = true,
                Action::Milk { .. } => seen[1] = true,
                Action::BedNap { .. } => seen[2] = true,
                Action::Scroll { .. } => seen[3] = true,
                Action::Campfire { .. } => seen[4] = true,
                Action::Snowball { .. } => seen[5] = true,
                Action::Gamer { .. } => seen[6] = true,
                Action::Guitar { .. } => seen[7] = true,
                Action::Juggle { .. } => seen[8] = true,
                Action::SnowAngel { .. } => seen[9] = true,
                Action::Fishing { .. } => seen[10] = true,
                Action::MusicVibe { .. } => seen[11] = true,
                Action::Walk { gait: WalkGait::Stroll, .. } => gaits[0] = true,
                Action::Walk { gait: WalkGait::Brisk, .. } => gaits[1] = true,
                Action::Walk { gait: WalkGait::Dash, .. } => gaits[2] = true,
                _ => {}
            }
        }
        assert!(seen.iter().all(|&v| v), "not all 12 scenes played: {seen:?}");
        assert!(gaits.iter().all(|&v| v), "not all 3 walk gaits occurred: {gaits:?}");
        assert!(saw_snowball, "Santa never launched a physical snowball");
    }

    #[test]
    fn rare_events_parachute_drop_and_firework_show() {
        let mut s = Santa::new(77);
        let dock = Some(DockZone { left: 200.0, right: 2300.0, top: 70.0 });
        let mut saw_parachute_prop = false;
        let mut saw_catch = false;
        let mut saw_firework = false;
        let mut saw_sparkler = false;
        // Fast-forward rare_timer to verify both alternating rare events cleanly!
        s.rare_timer = 1.0;
        for step in 0..2400 {
            if step == 900 {
                s.rare_timer = 0.1;
                s.action = Action::Idle { elapsed: 0.0, duration: 2.0 };
            }
            let out = s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 18, false);
            if let Some(pr) = out.prop {
                assert_eq!(pr.frame, SC_PARACHUTE);
                saw_parachute_prop = true;
            }
            if matches!(s.action, Action::CatchCelebrate { .. }) {
                saw_catch = true;
            }
            if out.events.firework.is_some() {
                saw_firework = true;
            }
            if out.events.sparkler.is_some() {
                saw_sparkler = true;
            }
        }
        assert!(saw_parachute_prop, "parachute gift never appeared");
        assert!(saw_catch, "Santa never caught the parachute gift");
        assert!(saw_firework, "Santa never launched a firework rocket");
        assert!(saw_sparkler, "Santa never waved a live sparkler");
    }

    #[test]
    fn music_reaction_triggers_headphones_vibe() {
        let mut s = Santa::new(33);
        let dock = Some(DockZone { left: 200.0, right: 2300.0, top: 70.0 });
        s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);
        assert!(!matches!(s.action, Action::MusicVibe { .. }));
        // User hits Play in Spotify / YouTube Music -> Santa puts on headphones!
        s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, true);
        assert!(matches!(s.action, Action::MusicVibe { .. }), "music start should trigger Headphones MusicVibe");
    }

    #[test]
    fn cursor_startles_bed_nap_and_busts_gamer() {
        let mut s = Santa::new(55);
        let dock = Some(DockZone { left: 200.0, right: 2300.0, top: 70.0 });
        s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 23, false);
        let sx = s.x;

        s.action = Action::BedNap { elapsed: 1.0, duration: 12.0, startled: false, spawned: true, said: true };
        s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], Some((sx + 10.0, 90.0)), 23, false);
        assert!(matches!(s.action, Action::BedNap { startled: true, .. }), "cursor should startle sleeping Santa");

        s.action = Action::Gamer { elapsed: 1.0, duration: 9.0, busted: false, said: false };
        s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], Some((sx + 10.0, 90.0)), 15, false);
        assert!(matches!(s.action, Action::Gamer { busted: true, .. }), "cursor should bust Gamer Santa");
    }

    #[test]
    fn builds_snowman_buddy_and_reacts_when_cursor_sweeps_it() {
        let mut s = Santa::new(88);
        let dock = Some(DockZone { left: 200.0, right: 2300.0, top: 70.0 });
        s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);
        s.action = Action::BuildSnowman { elapsed: 3.5, duration: 4.5, spawned: false };
        let out = s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);
        assert!(s.buddy.is_some(), "BuildSnowman should spawn a buddy snowman");
        let bx = s.buddy.unwrap().x;
        // Let buddy age past 0.8 s, then sweep cursor across it
        for _ in 0..65 {
            s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);
        }
        let out2 = s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], Some((bx, 85.0)), 15, false);
        assert!(out.events.splash.is_some() && out2.events.splash.is_some());
        assert!(s.buddy.is_none(), "cursor sweep should crumble buddy snowman into snow");
        assert!(matches!(s.action, Action::Surprised { .. }), "Santa should gasp surprised when buddy crumbles");
    }

    #[test]
    fn countdown_formats_december_and_new_year() {
        let (dec, n1) = format_ny_countdown(2026, 12, 20, 0, 30, 0);
        assert!(n1 >= 7 && dec[0] == 15, "December countdown should start with snowflake: {dec:?}");
        let (last_hr, n2) = format_ny_countdown(2026, 12, 31, 23, 45, 10);
        assert!(n2 >= 7 && last_hr[0] == 15);
        let (ny, n3) = format_ny_countdown(2027, 1, 1, 0, 0, 5);
        assert_eq!(n3, 6, "Jan 1 should show snowflake + 4-digit year");
        assert_eq!(&ny[..6], &[15, -1, 2, 0, 2, 7]);
        let (_, n4) = format_ny_countdown(2027, 6, 15, 12, 0, 0);
        assert_eq!(n4, 0, "Summer should hide New Year countdown");
    }

    #[test]
    fn calm_scenes_stay_low_fps_while_jumps_boost_lively() {
        let mut s = Santa::new(101);
        let dock = Some(DockZone { left: 200.0, right: 2300.0, top: 70.0 });
        s.step(1.0 / 30.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);

        for calm_action in [
            Action::Cookie { elapsed: 2.0, duration: 10.0, said: true },
            Action::Campfire { elapsed: 2.0, duration: 10.0, said: true },
            Action::BedNap { elapsed: 2.0, duration: 10.0, startled: false, spawned: true, said: true },
            Action::Walk { target: s.x + 120.0, speed: 44.0, phase: 0.0, gait: WalkGait::Stroll },
        ] {
            s.action = calm_action;
            s.speech = None;
            let out = s.step(1.0 / 30.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);
            assert!(!out.events.lively, "calm action {calm_action:?} should not force 60fps");
        }

        s.action = Action::Jump { elapsed: 0.1, crouch: 0.06, air: 0.5, land: 0.14, height: 60.0, vx: 20.0, flip: true, wave: false, landed: false };
        let out_jump = s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);
        assert!(out_jump.events.lively, "jump must boost to lively FPS");
    }

    #[test]
    fn click_double_click_and_pet_trigger_santa_reactions() {
        let mut s = Santa::new(202);
        let dock = Some(DockZone { left: 200.0, right: 2300.0, top: 70.0 });
        let bar = Some(MenuBarZone { left: 600.0, right: 1120.0, bottom_y: 1412.0, height: 28.0 });
        s.step(1.0 / 60.0, 2560.0, 1440.0, dock, bar, [0.0; 4], None, 15, false);
        let sx = s.x;

        // 1. Single click -> flip jump
        let out_click = s.step_with_input(
            1.0 / 60.0,
            2560.0,
            1440.0,
            dock,
            bar,
            [0.0; 4],
            Some((sx, 95.0)),
            15,
            false,
            SantaInput { left_clicked: true, throw_snowball: false },
        );
        assert!(out_click.events.lively);
        assert!(matches!(s.action, Action::Jump { flip: true, .. }), "first click should trigger flip jump");

        // 2. Second click within 0.2s (double-click) -> instant Firework show!
        s.step(0.15, 2560.0, 1440.0, dock, bar, [0.0; 4], Some((sx, 95.0)), 15, false);
        s.step_with_input(
            1.0 / 60.0,
            2560.0,
            1440.0,
            dock,
            bar,
            [0.0; 4],
            Some((sx, 95.0)),
            15,
            false,
            SantaInput { left_clicked: true, throw_snowball: false },
        );
        assert!(matches!(s.action, Action::Firework { .. }), "double-click should launch fireworks");

        // 3. Another double-click later -> summons reindeer sleigh!
        s.action = Action::Idle { elapsed: 0.0, duration: 5.0 };
        s.step(1.0, 2560.0, 1440.0, dock, bar, [0.0; 4], Some((sx, 95.0)), 15, false);
        s.step_with_input(
            1.0 / 60.0,
            2560.0,
            1440.0,
            dock,
            bar,
            [0.0; 4],
            Some((sx, 95.0)),
            15,
            false,
            SantaInput { left_clicked: true, throw_snowball: false },
        );
        s.step(0.12, 2560.0, 1440.0, dock, bar, [0.0; 4], Some((sx, 95.0)), 15, false);
        s.step_with_input(
            1.0 / 60.0,
            2560.0,
            1440.0,
            dock,
            bar,
            [0.0; 4],
            Some((sx, 95.0)),
            15,
            false,
            SantaInput { left_clicked: true, throw_snowball: false },
        );
        assert!(matches!(s.journey, Journey::CallSleighUp { .. }), "alternating double-click should summon reindeer sleigh");

        // 4. Cursor pet/scratch gesture without clicking -> joy burst & dance!
        let mut s2 = Santa::new(303);
        s2.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);
        let sx2 = s2.x;
        let mut saw_joy_trail = false;
        for &offset in &[-18.0, 18.0, -18.0, 18.0, -18.0] {
            let out = s2.step(0.05, 2560.0, 1440.0, dock, None, [0.0; 4], Some((sx2 + offset, 95.0)), 15, false);
            if out.events.trail.is_some() {
                saw_joy_trail = true;
            }
        }
        assert!(saw_joy_trail, "cursor pet/scratch should emit joy sparkles");
        assert!(matches!(s2.action, Action::Wiggle { .. } | Action::Hopak { .. } | Action::Disco { .. }));
    }

    #[test]
    fn thrown_snowball_triggers_dodge_or_splat_and_revenge_throw() {
        let mut s = Santa::new(404);
        let dock = Some(DockZone { left: 200.0, right: 2300.0, top: 70.0 });
        s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);
        let sx = s.x;

        // Throw snowball from upper screen toward Santa
        let throw_out = s.step_with_input(
            1.0 / 60.0,
            2560.0,
            1440.0,
            dock,
            None,
            [0.0; 4],
            Some((sx + 380.0, 620.0)),
            15,
            false,
            SantaInput { left_clicked: false, throw_snowball: true },
        );
        assert!(throw_out.events.snowball.is_some(), "throw_snowball must launch physical snowball");
        assert!(s.incoming.is_some(), "incoming snowball should be tracked");

        let mut saw_reaction = false;
        let mut saw_revenge_throw = false;
        for _ in 0..220 {
            let out = s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], Some((sx + 380.0, 620.0)), 15, false);
            if matches!(s.action, Action::Jump { .. } | Action::Surprised { .. }) {
                saw_reaction = true;
            }
            if out.events.snowball.is_some() {
                saw_revenge_throw = true;
            }
        }
        assert!(saw_reaction, "Santa must dodge or react to incoming snowball");
        assert!(saw_revenge_throw, "Santa must hurl a revenge snowball back toward cursor");
    }

    #[test]
    fn rotations_keep_the_jump_atlas_aspect_ratio() {
        let mut santa = Santa::new(505);
        let dock = Some(DockZone { left: 200.0, right: 2300.0, top: 70.0 });
        for scale in [0.65, 1.0, 1.5] {
            santa.set_tuning(MascotTuning { scale, ..Default::default() });
            let step = |s: &mut Santa| s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);
            step(&mut santa);
            let flip = Action::Jump {
                elapsed: 0.0, crouch: 0.1, air: 0.54, land: 0.1, height: 50.0, vx: 0.0, flip: true, wave: false, landed: false,
            };
            for action in [flip, santa.start_snowball_roll(3, 0.0)] {
                santa.action = action;
                let mut spinning = 0;
                for _ in 0..40 {
                    if let Some(draw) = step(&mut santa).santa.filter(|draw| draw.frame == F_JUMP) {
                        spinning += 1;
                        assert!((draw.width / draw.height - FRAME_W as f32 / FRAME_H as f32).abs() < 0.001);
                    }
                }
                assert!(spinning >= 30);
            }
        }
    }

    #[test]
    fn roll_crossfades_without_skipping_the_curl_on_short_docks() {
        for right in [300.0, 2300.0] {
            let mut santa = Santa::new(505);
            let dock = Some(DockZone { left: 200.0, right, top: 70.0 });
            let step = |s: &mut Santa| s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);
            step(&mut santa);
            santa.action = santa.start_snowball_roll(0, 160.0);
            let mut previous = 0.0;
            let mut full = false;
            let mut pops = 0;
            for _ in 0..360 {
                let out = step(&mut santa);
                let opacity = out.snowball.map_or(0.0, |ball| ball.opacity);
                assert!((opacity - previous).abs() < 0.17);
                if opacity > 0.0 && opacity < 1.0 {
                    assert!(out.santa.is_some());
                }
                full |= opacity == 1.0;
                pops += usize::from(out.events.snowball_pop.is_some());
                previous = opacity;
                if full && opacity == 0.0 {
                    break;
                }
            }
            assert!(full && previous == 0.0);
            assert_eq!(pops, 1);
        }
    }

    #[test]
    fn snowball_roll_gathers_snow_pops_and_emits_star_aura() {
        let mut s = Santa::new(505);
        let dock = Some(DockZone { left: 200.0, right: 2300.0, top: 70.0 });
        s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);
        s.action = s.start_snowball_roll(0, 160.0);

        let mut max_diam = 0.0_f32;
        let mut saw_scoop = false;
        let mut saw_crack = false;
        let mut saw_pop = false;
        let mut saw_aura = false;
        for _ in 0..420 {
            let out = s.step(1.0 / 60.0, 2560.0, 1440.0, dock, None, [0.0; 4], None, 15, false);
            if let Some(sb) = out.snowball {
                max_diam = max_diam.max(sb.diameter);
                if sb.crack > 0.2 {
                    saw_crack = true;
                }
            }
            if out.events.scoop.is_some() {
                saw_scoop = true;
            }
            if out.events.snowball_pop.is_some() {
                saw_pop = true;
            }
            if out.aura.is_some_and(|a| a.intensity > 0.2) {
                saw_aura = true;
            }
        }
        assert!(saw_scoop, "rolling snowball must scoop dock snow");
        assert!(max_diam > 85.0, "rolling snowball must visibly grow: max_diam={max_diam}");
        assert!(saw_crack, "snowball must crack/swell before popping");
        assert!(saw_pop, "snowball must explode into flying snow at the end");
        assert!(saw_aura, "Santa must emit twinkling star aura during snowball roll & pop");
    }
}

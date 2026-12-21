use super::MascotKind;
use driftdock_ipc::DriftDockSettings;
use std::sync::OnceLock;

// One catalogue feeds the scheduler and the Settings checkboxes. Parse once on reload,
// never on the render path. Santa keeps his own MoveKind bag.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spec {
    pub id: &'static str,
    pub min: f32,
    pub max: f32,
    pub cooldown: f32,
    weight: u32,
    when: &'static str,
    pub edge: bool,
}
pub fn skills(kind: MascotKind) -> &'static [Spec] {
    use MascotKind::*;
    static SETS: OnceLock<Vec<Vec<Spec>>> = OnceLock::new();
    let sets = SETS.get_or_init(|| {
        static JSON: OnceLock<serde_json::Value> = OnceLock::new();
        let data = JSON.get_or_init(|| {
            serde_json::from_str(include_str!("../../../settings/src/season-skills.json")).expect("built-in skill catalogue")
        });
        driftdock_ipc::CHARACTERS
            .iter()
            .map(|&kind| {
                let group = format!("{kind:?}").to_lowercase();
                let rows = |s: &str| data[s].as_array().into_iter().flatten();
                rows("common")
                    .filter(|_| matches!(kind, Fox | Cat | Frog))
                    .chain(rows(&group))
                    .map(|row| {
                        let number = |key: &str| row[key].as_f64().unwrap_or_default() as f32;
                        Spec {
                            id: row["id"].as_str().unwrap(),
                            min: number("min"),
                            max: number("max"),
                            cooldown: number("cooldown"),
                            weight: number("weight") as u32,
                            when: row["when"].as_str().unwrap_or("any"),
                            edge: row["edge"] == true,
                        }
                    })
                    .collect()
            })
            .collect()
    });
    driftdock_ipc::CHARACTERS.iter().position(|k| *k == kind).map_or(&[], |i| sets[i].as_slice())
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub disabled: u32,
    pub ukrainian: bool,
    pub preview: Option<(u64, usize)>,
}
impl Options {
    pub fn from_settings(dd: &DriftDockSettings, kind: MascotKind) -> Self {
        let config = &dd.mascot_config;
        let mut result = Self { ukrainian: dd.language.starts_with("uk"), ..Default::default() };
        if config.disabled_characters.contains(&kind) {
            result.disabled = u32::MAX;
        }
        for (i, s) in skills(kind).iter().enumerate() {
            let id = format!("{kind:?}.{}", s.id);
            if config.disabled_skills.iter().any(|d| d.eq_ignore_ascii_case(&id)) {
                result.disabled |= 1 << i;
            }
            if config.preview_skill.eq_ignore_ascii_case(&id) {
                result.preview = Some((config.preview_at, i));
            }
        }
        result
    }
    pub fn allows(&self, i: usize) -> bool {
        self.disabled & (1 << i) == 0
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Context {
    pub hour: u32,
    pub music: bool,
    pub rain: bool,
    pub near: bool,
    pub idle: f32,
    pub fast: bool,
    pub wave: bool,
    pub pet: bool,
    pub click: bool,
    pub dock: bool,
}
impl Spec {
    fn odds(&self, c: Context) -> u32 {
        let ok = match self.when {
            "night" => !(6..22).contains(&c.hour) || c.idle >= 300.,
            "evening" => !(6..20).contains(&c.hour),
            "day" => (6..20).contains(&c.hour),
            "near" => c.near,
            "fast" => c.fast,
            "rain" => c.rain,
            "music" => c.music,
            "pet" => c.pet,
            "wave" => c.wave,
            "click" => c.click || c.music,
            "any" => true,
            _ => false,
        };
        if !ok || self.edge && !c.dock {
            return 0;
        }
        self.weight * if (c.rain && self.id == "puddles") || (c.music && matches!(self.id,"dance"|"happyFeet")) { 3 } else { 1 }
    }
}
#[derive(Default, Debug)]
pub struct Bag {
    used: u16,
    last: Option<usize>,
    waits: [f32; 11],
}
impl Bag {
    pub fn tick(&mut self, dt: f32) {
        for w in &mut self.waits {
            *w = (*w - dt).max(0.);
        }
    }
    pub fn record(&mut self, i: usize, s: &Spec) {
        self.used |= 1 << i;
        self.last = Some(i);
        self.waits[i] = s.cooldown;
    }
    // N = 1 intervening action, including across bag boundaries. Leave the actor
    // idle if only the previous action is eligible. Explicit user gestures override the bag.
    pub fn next(&mut self, list: &[Spec], ctx: Context, opt: Options, random: f32) -> Option<usize> {
        for _ in 0..2 {
            let mut choices = [0; 11];
            let mut sum = 0;
            for (i, s) in list.iter().enumerate() {
                if self.used & (1 << i) == 0 && self.last != Some(i) && self.waits[i] == 0. && opt.allows(i) {
                    choices[i] = s.odds(ctx);
                    sum += choices[i];
                }
            }
            if sum > 0 {
                let mut roll = ((random * sum as f32) as u32).min(sum - 1);
                for (i, w) in choices.into_iter().enumerate() {
                    if roll < w {
                        self.record(i, &list[i]);
                        return Some(i);
                    }
                    roll -= w;
                }
            }
            self.used = 0;
        }
        None
    }
}

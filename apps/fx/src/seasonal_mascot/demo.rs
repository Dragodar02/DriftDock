//! Only used by Test-FxSmoke.ps1. The clock starts on the first rendered frame.
use super::{MascotKind, planner::skills};
use std::time::Instant;

#[derive(Default)]
pub struct Demo {
    start: Option<Instant>,
    slot: Option<usize>,
    captures: u8,
    single: Option<usize>,
    active: bool,
}
impl Demo {
    pub fn new() -> Self {
        if crate::smoke_seconds().is_none() {
            return Self::default();
        }
        let flag = std::env::args().find_map(|s| s.strip_prefix("--show-skills=").map(str::to_owned));
        Self { active: flag.is_some(), single: flag.and_then(|s| s.parse().ok()), ..Self::default() }
    }
    pub fn tick(&mut self, kind: MascotKind) -> (Option<usize>, Option<(usize, u8)>) {
        if !self.active {
            return (None, None);
        }
        let elapsed = self.start.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
        let list = skills(kind);
        let interval = if !matches!(kind, MascotKind::Santa | MascotKind::Fox | MascotKind::Frog | MascotKind::Cat) && self.single.is_none()
        {
            9.
        } else if kind == MascotKind::Santa {
            8.
        } else if let Some(i) = self.single {
            list.get(i).map_or(10., |s| s.max)
        } else {
            15.
        };
        let slot = (elapsed / interval) as usize;
        let i = self.single.unwrap_or(slot);
        let Some(spec) = list.get(i) else { return (None, None) };
        let mut force = None;
        if self.slot != Some(slot) {
            self.slot = Some(slot);
            self.captures = 0;
            force = Some(i);
            crate::log!("skill demo {kind:?} {i} {}", spec.id);
        }
        if self.single.is_none() {
            let offsets: &[f32] = match spec.id {
                "burrow" => &[1.4, 3.2, 5.6, 7.5, 9.3],
                "puddles" => &[1.9, 3.8, 5.7, 7.6, 9.5],
                _ => &[if spec.min > 0. { spec.min * 0.49 } else { 2.1 }],
            };
            if offsets.get(self.captures as usize).is_some_and(|t| elapsed - interval * slot as f32 >= *t) {
                self.captures += 1;
                return (force, Some((i, self.captures)));
            }
        }
        (force, None)
    }
}

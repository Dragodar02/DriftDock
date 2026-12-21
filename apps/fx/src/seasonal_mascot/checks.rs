use super::*;

fn actors() -> impl Iterator<Item = MascotKind> {
    driftdock_ipc::CHARACTERS.iter().copied().filter(|k| *k != MascotKind::Santa)
}
fn conditions(hour: u32) -> Context {
    Context { hour, rain: true, near: true, fast: true, wave: true, click: true, pet: true, music: true, idle: 400., dock: true }
}
#[test]
fn full_bags_include_gestures_and_conditionals_once_when_available() {
    for actor in actors() {
        let rows = skills(actor);
        assert_eq!(rows.len(), 11, "{actor:?}");
        let mut bag = Bag::default();
        let mut seen = 0;
        for n in 0..11 {
            // Alternate day and evening as needed for mutually exclusive slots.
            let hour = if actor == MascotKind::Cat && seen & (1 << 7) != 0 { 22 } else { 13 };
            let id = bag.next(rows, conditions(hour), Options::default(), 0.42).unwrap();
            assert_eq!(seen & (1 << id), 0, "{actor:?} repeated {} at {n}", rows[id].id);
            seen |= 1 << id;
        }
        assert_eq!(seen, 2047);
        let mut last = None;
        for n in 0..140 {
            bag.tick(61.);
            let id = bag.next(rows, conditions(n % 24), Options::default(), (n % 7) as f32 / 7.).unwrap();
            assert_ne!(last, Some(id), "N=1 including across refills");
            last = Some(id);
        }
    }
}
#[test]
fn cooldowns_cannot_be_bypassed_by_a_refill_or_by_filtering() {
    for actor in actors() {
        let rows = skills(actor);
        for (i, s) in rows.iter().enumerate().filter(|(_, s)| s.cooldown > 0.) {
            let mut bag = Bag::default();
            let other = (i + 1) % 11;
            bag.record(i, s);
            bag.record(other, &rows[other]);
            let opt = Options { disabled: !(1 << i), ..Default::default() };
            let ctx = conditions(if s.id == "concert" { 21 } else { 12 });
            bag.tick(s.cooldown - 0.1);
            assert_eq!(bag.next(rows, ctx, opt, 0.), None);
            bag.tick(0.11);
            assert_eq!(bag.next(rows, ctx, opt, 0.), Some(i), "{}", s.id);
        }
    }
}
#[test]
fn all_actions_bound_motion_in_dip_finish_and_cancel() {
    for kind in actors() {
        for (i, s) in skills(kind).iter().enumerate() {
            for side in [-1, 0, 1] {
                for scale in [0.65, 1.5] {
                    let mut m = SeasonalMascot::new(220);
                    m.view = View { size: [260., 190.], side, hour: 21, ceiling: 170., dock: true, ..Default::default() };
                    m.set_tuning(MascotTuning { scale, ..Default::default() });
                    m.force = Some(i);
                    let zone = Some(DockZone { left: 60., right: 100., top: 46. });
                    for tick in 0..=(s.max * 20.).ceil() as usize + 2 {
                        let out = m.step(kind, 0.05, zone, [0.; 4], None, false, SantaInput::default());
                        if tick == 0 {
                            assert!(m.forced, "{kind:?} {}", s.id);
                        }
                        for l in out.layers.items.into_iter().flatten() {
                            let p = l.sprite;
                            // Check the four actual vertices around the same pivot as santaVertex.
                            let (sin, cos) = p.angle.sin_cos();
                            for dx in [-0.5 * p.width, 0.5 * p.width] {
                                for dy in [-0.5 * p.height, 0.5 * p.height] {
                                    let x = p.x + cos * dx - sin * dy;
                                    let y = p.y + p.height * 0.5 + sin * dx + cos * dy;
                                    assert!(
                                        (-0.001..=260.001).contains(&x) && (-0.001..=190.001).contains(&y),
                                        "{kind:?} {} {p:?} at {x},{y}",
                                        s.id
                                    );
                                }
                            }
                        }
                    }
                    assert!(!m.forced, "{kind:?} {} exceeded max", s.id);
                    m.force = Some(i);
                    m.step(kind, 0.05, zone, [0.; 4], None, false, SantaInput::default());
                    m.cancel(); // Screen::set_covered(true) uses this same path.
                    assert!(!m.initialized && !m.forced && m.y_off == 0.);
                    let cleared = m.step(kind, 0.05, None, [0.; 4], None, false, SantaInput::default());
                    assert!(cleared.draw.is_none() && cleared.layers.items[0].is_none());
                }
            }
        }
    }
}
#[test]
fn props_are_premultiplied_and_each_frame_has_ink() {
    let stride = 40 * props::COUNT as usize * 4;
    for n in 0..props::COUNT as usize {
        let mut ink = 0;
        for row in props::RGBA.chunks_exact(stride) {
            for p in row[n * 160..(n + 1) * 160].as_chunks::<4>().0 {
                assert!(p[..3].iter().all(|c| *c <= p[3]));
                ink += u32::from(p[3]);
            }
        }
        assert!(ink > 0);
    }
}

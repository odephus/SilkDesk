//! Deterministic natural-behavior and rendered-hair regressions, no Win32 pointer I/O.
#[allow(dead_code)]
#[path = "../src/render.rs"]
mod render;
#[allow(dead_code)]
#[path = "../src/sim.rs"]
mod sim;
use sim::{Bounds, Mode, Species, Spider, V};
use std::collections::BTreeMap;
const B: Bounds = Bounds {
    left: 0.,
    top: 0.,
    right: 1536.,
    bottom: 864.,
};
const FAR: V = V::new(-1000., -1000.);
const DT: f32 = 1. / 60.;

#[test]
fn natural_idle_bouts_are_species_specific_and_motion_remains_bounded() {
    for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
        let mut s = Spider::new(B, FAR);
        s.set_species(species, B);
        s.nudge(B.center(), B);
        s.set_tease(false);
        s.set_web_enabled(false);
        let mut counts = BTreeMap::new();
        let (mut walked, mut stationary_time, mut turn_max, mut foot_max) =
            (0f32, 0f32, 0f32, 0f32);
        let mut changes = 0;
        let mut last_mode = s.mode;
        let mut last = s.pos;
        let mut heading = s.heading;
        for _ in 0..7200 {
            s.tick(DT, FAR, B);
            *counts.entry(format!("{:?}", s.mode)).or_insert(0usize) += 1;
            if s.mode != last_mode {
                changes += 1;
                last_mode = s.mode;
            }
            let delta = (s.pos - last).len();
            walked += delta;
            assert!(delta < 18., "teleport: {species:?}");
            if delta < 0.05 {
                stationary_time += DT;
            }
            let turn = (s.heading - heading + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            turn_max = turn_max.max(turn.abs());
            for leg in &s.legs {
                assert!(leg.foot.x.is_finite() && leg.foot.y.is_finite());
                foot_max = foot_max.max((leg.foot - s.pos).len());
            }
            last = s.pos;
            heading = s.heading;
        }
        assert!(walked > 20. && changes > 2 && stationary_time > 1.);
        assert!(turn_max < 0.4 && foot_max < 170.);
        println!("{species:?}: idle 120s walked={walked:.1}px stationary={stationary_time:.1}s transitions={changes} maxturn={:.1}deg foot={foot_max:.1}px modes={counts:?}",turn_max.to_degrees());
    }
}

#[test]
fn cursor_reaction_is_bounded_during_repeated_encounters_then_recovers() {
    for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
        let mut s = Spider::new(B, FAR);
        s.set_species(species, B);
        s.set_web_enabled(false);
        s.set_tease(true);
        s.nudge(B.center(), B);
        let mut recent = 0;
        let mut early = 0;
        let mut prev = s.mode;
        for i in 0..7200 {
            // Alternating calm nearby cursor bouts and short absences; no physical cursor move.
            let cursor = if i % 600 < 450 {
                s.pos + V::new(-105., 30.)
            } else {
                FAR
            };
            s.tick(DT, cursor, B);
            if matches!(s.mode, Mode::Flee | Mode::Pounce) && s.mode != prev {
                if i < 3600 {
                    early += 1;
                } else {
                    recent += 1;
                }
            }
            prev = s.mode;
        }
        s.set_tease(false);
        for _ in 0..1800 {
            s.tick(DT, FAR, B);
            assert!(s.mode != Mode::Pounce);
        }
        assert!(
            recent < 25 && early < 25,
            "continuous attack/escape loop {species:?}"
        );
        assert!(s.lift < 0.001);
        println!("{species:?}: repeated encounter reaction transitions early={early}, late={recent}, trust={:.2} stress={:.2}",s.care.trust,s.care.stress);
    }
}

#[test]
fn rendered_surface_edge_metrics_for_each_species() {
    let size = render::SIZE as usize;
    for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
        let mut s = Spider::new(B, FAR);
        s.set_species(species, B);
        s.resize(1.5);
        s.nudge(B.center(), B);
        s.set_tease(false);
        let img = render::spider(&s);
        let (mut opaque, mut thin, mut isolated, mut colors) =
            (0usize, 0usize, 0usize, std::collections::HashSet::new());
        for (i, p) in img.iter().enumerate() {
            let alpha = p >> 24;
            if alpha > 192 {
                opaque += 1;
                colors.insert(p & 0xffffff);
            }
            if (24..=192).contains(&alpha) {
                thin += 1;
                let (x, y) = (i % size, i / size);
                if x > 3
                    && y > 3
                    && x < size - 4
                    && y < size - 4
                    && !(y - 3..=y + 3)
                        .any(|yy| (x - 3..=x + 3).any(|xx| img[yy * size + xx] >> 24 > 192))
                {
                    isolated += 1;
                }
            }
        }
        assert!(opaque > 250 && thin > 30 && colors.len() > 40);
        println!("{species:?}: opaque={opaque}, thin_alpha={thin}, thin_3px_away={isolated}, opaque_colors={}",colors.len());
    }
}

#[test]
fn stationary_safe_pointer_becomes_familiar_and_novel_close_pointer_still_startles() {
    for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
        let start = Spider::new(B, FAR).pos;
        let familiar = start + V::new(-130., 0.);
        let mut s = Spider::new(B, familiar);
        s.set_species(species, B);
        s.set_web_enabled(false);
        s.set_tease(true);
        let initial = s.behavior();
        let mut peak_hab = initial.habituation;
        for _ in 0..3600 {
            s.tick(DT, familiar, B);
            let p = s.behavior();
            for v in [p.energy, p.vigilance, p.habituation, p.curiosity] {
                assert!(v.is_finite() && (0.0..=1.).contains(&v));
            }
            assert!(p.bout_age.is_finite() && p.bout_age >= 0.);
            peak_hab = peak_hab.max(p.habituation);
        }
        let before = s.behavior();
        let novel = s.pos; // an abrupt pointer arrival directly on body
        let mut defensive = false;
        let mut peak_vigilance = before.vigilance;
        let mut min_hab = before.habituation;
        for _ in 0..60 {
            s.tick(DT, novel, B);
            let p = s.behavior();
            peak_vigilance = peak_vigilance.max(p.vigilance);
            min_hab = min_hab.min(p.habituation);
            defensive |= s.mode == Mode::Flee;
        }
        println!("{species:?}: familiarity {:.2}->{:.2} (peak {:.2}), novelty vigilance {:.2}->{:.2}, hab {:.2}->{:.2}, defense={defensive}",initial.habituation,before.habituation,peak_hab,before.vigilance,peak_vigilance,before.habituation,min_hab);
        assert!(
            peak_hab > initial.habituation + 0.15,
            "safe cursor never became familiar"
        );
        assert!(defensive, "novel dangerous cursor ceased to startle");
        assert!(peak_vigilance > before.vigilance || peak_vigilance > 0.95);
        assert!(min_hab < before.habituation + 0.01);
    }
}

#[test]
fn physical_setae_add_visible_attached_pixels_and_follow_live_mesh() {
    let size = render::SIZE as usize;
    for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
        assert!(
            render::physical_setae_count(species) > 300,
            "no real guide fibers"
        );
        let mut s = Spider::new(B, FAR);
        s.set_species(species, B);
        s.resize(1.5);
        s.nudge(B.center(), B);
        s.set_tease(false);
        s.set_web_enabled(false);
        assert!(s.offer_food_at(B, B.center() + V::new(-320., 90.)));
        let mut previous_mask: Option<Vec<bool>> = None;
        let mut changes = 0;
        let (mut min_changed, mut min_external) = (usize::MAX, usize::MAX);
        for i in 0..240 {
            s.tick(DT, FAR, B);
            if i % 24 != 0 {
                continue;
            }
            let fur = render::spider(&s);
            let naked = render::spider_without_setae(&s);
            assert_eq!(fur.len(), naked.len());
            let mut count = 0;
            let mut external = 0;
            let mut mask = vec![false; fur.len()];
            for (j, (&a, &b)) in fur.iter().zip(naked.iter()).enumerate() {
                mask[j] = a != b;
                if a != b {
                    count += 1;
                }
                if a >> 24 > 9 && b >> 24 == 0 {
                    external += 1;
                }
                // Fur must remain correctly premultiplied and bounded.
                let alpha = a >> 24;
                for shift in [0, 8, 16] {
                    assert!(((a >> shift) & 255) <= alpha);
                }
                if alpha > 192 {
                    let (x, y) = (j % size, j / size);
                    assert!(x > 0 && y > 0 && x < size - 1 && y < size - 1);
                }
            }
            min_changed = min_changed.min(count);
            min_external = min_external.min(external);
            assert!(count > 50, "guide fibers invisible in actual runtime frame");
            if previous_mask.as_ref().is_some_and(|v| v != &mask) {
                changes += 1;
            }
            previous_mask = Some(mask);
        }
        assert!(changes > 3, "hair mask appears detached/static");
        assert!(
            min_external > 50,
            "physical hairs fail to add visible silhouette pixels"
        );
        println!("{species:?} real fibers={} min changed pixels={min_changed} min newly visible pixels={min_external} changed poses={changes}",render::physical_setae_count(species));
    }
}

#[test]
fn self_probe_prey_and_pointer_signals_remain_distinct_on_real_silk() {
    use sim::web_physics::{Corner, WebPhysics};
    let mut web = WebPhysics::new(B.center(), Species::DarwinBark);
    web.reset_corner(B, Corner::TopRight, Species::DarwinBark);
    while let Some(t) = web.next_target() {
        assert!(web.advance_at(t));
    }
    for _ in 0..120 {
        web.tick(DT, FAR);
    }
    let hub = web.hub();
    let (a, b, _, _) = web
        .web_lines()
        .find(|(a, b, _, capture)| {
            *capture && (*a - *b).len() > 4. && ((*a + *b) * 0.5 - hub).len() < 100.
        })
        .unwrap();
    let prey = (a + b) * 0.5;
    let radial = web
        .web_lines()
        .find_map(|(a, b, _, capture)| (!capture && (a - b).len() > 8.).then_some((a + b) * 0.5))
        .unwrap();
    assert!(web.self_probe(radial));
    assert!(
        web.disturbance().is_none(),
        "own feet should not be interpreted as pointer disturbance"
    );
    assert!(
        web.prey_signal().is_none(),
        "own feet should not be interpreted as prey"
    );
    assert!(!web.prey_struggle(FAR, 0.3, 0.8));
    assert!(web.prey_struggle(prey, 0.7, 0.8));
    let (p, strong) = web
        .prey_signal()
        .expect("real trapped prey emits physical signal");
    assert!((p - prey).len() < 15. && strong > 0.);
    assert!(
        web.disturbance().is_none(),
        "prey falsely became pointer disturbance"
    );
    for _ in 0..120 {
        web.tick(DT, FAR);
    }
    assert!(web.touch_at(prey) || web.touch_at(web.nearest_capture(prey, 15.).unwrap()));
    assert!(
        web.disturbance().is_some(),
        "actual external pointer touch lost"
    );
}

#[test]
fn darwin_waits_on_completed_orb_and_reacts_to_trapped_food() {
    let mut s = Spider::new(B, FAR);
    s.set_species(Species::DarwinBark, B);
    s.set_tease(false);
    for _ in 0..24000 {
        s.tick(DT, FAR, B);
        if s.threads.complete() {
            break;
        }
    }
    assert!(s.threads.complete());
    let mut monitoring = 0;
    for _ in 0..3600 {
        s.tick(DT, FAR, B);
        monitoring +=
            matches!(s.mode, Mode::Hub | Mode::Probe | Mode::Watch | Mode::Groom) as usize;
    }
    assert!(
        monitoring > 2400,
        "orb-weaver did not spend most quiet time monitoring"
    );
    let (a, b, _, _) = s
        .threads
        .web_lines()
        .find(|(a, b, _, capture)| *capture && (*a - *b).len() > 6.)
        .unwrap();
    let prey = (a + b) * 0.5;
    let meals = s.care.meals;
    assert!(s.offer_food_at(B, prey));
    let mut observed_signal = false;
    let mut last = s.pos;
    for _ in 0..3600 {
        s.tick(DT, FAR, B);
        observed_signal |= s.threads.prey_signal().is_some();
        assert!((s.pos - last).len() < 20.);
        last = s.pos;
        if s.food.is_none() {
            break;
        }
    }
    assert!(observed_signal, "captured prey did not vibrate real silk");
    assert!(s.food.is_none() && s.care.meals == meals + 1);
    println!("Darwin monitoring frames={monitoring}/3600 and captured food consumed");
}

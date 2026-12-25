//! v0.10 beta virtual hunting and gesture tests: all input is simulated in memory.
#[allow(dead_code)]
#[path = "../src/sim.rs"]
mod sim;
use sim::{Bounds, Gesture, HuntStage, Mode, PreyKind, Species, Spider, V};

const B: Bounds = Bounds {
    left: 0.,
    top: 0.,
    right: 1536.,
    bottom: 864.,
};
const FAR: V = V::new(-1000., -1000.);
const DT: f32 = 1. / 60.;

#[test]
fn real_moving_prey_hunt_lifecycle_differs_by_species_and_earns_meal_only_after_contact() {
    for species in [Species::Wolf, Species::Jumping] {
        let mut s = Spider::new(B, FAR);
        s.set_species(species, B);
        s.set_tease(false);
        s.nudge(B.center(), B);
        let click = B.center() + V::new(-300., 90.);
        let start_meals = s.care.meals;
        let trust = s.care.trust;
        assert!(s.offer_food_at(B, click));
        let f = s.food.as_ref().unwrap();
        assert!((f.pos - click).len() < 0.01);
        assert_eq!(
            f.kind,
            if species == Species::Wolf {
                PreyKind::Beetle
            } else {
                PreyKind::Fly
            }
        );
        assert!(!s.offer_food_at(B, B.center()));
        let mut stages = Vec::new();
        let mut prior = None;
        let (mut prey_walked, mut spider_walked, mut contact_dist) = (0f32, 0f32, f32::MAX);
        let (mut old_prey, mut old_spider) = (click, s.pos);
        let mut secured = false;
        let mut feeding = false;
        let mut time = 0.;
        for _ in 0..7200 {
            s.tick(DT, FAR, B);
            time += DT;
            let d = (s.pos - old_spider).len();
            assert!(d < 20., "body teleported");
            spider_walked += d;
            old_spider = s.pos;
            if let Some(f) = s.food.as_ref() {
                assert!(f.pos.x.is_finite() && f.pos.y.is_finite());
                assert!(
                    f.pos.x >= B.left
                        && f.pos.x <= B.right
                        && f.pos.y >= B.top
                        && f.pos.y <= B.bottom
                );
                assert!(f.phase.is_finite() && (0.0..=1.0).contains(&f.phase));
                let moved = (f.pos - old_prey).len();
                prey_walked += moved;
                assert!(
                    moved < 36.,
                    "prey teleported during simulation: {species:?} {:?}, {moved}",
                    f.stage
                );
                old_prey = f.pos;
                if prior != Some(f.stage) {
                    stages.push(f.stage);
                    prior = Some(f.stage);
                }
                if matches!(
                    f.stage,
                    HuntStage::Secure | HuntStage::Wrap | HuntStage::Feed
                ) {
                    if !secured {
                        contact_dist = (f.pos - s.pos).len();
                    }
                    secured = true;
                }
                if f.stage == HuntStage::Feed && f.phase > 0.1 {
                    feeding = true;
                    assert!(secured);
                }
                assert_eq!(
                    s.care.meals, start_meals,
                    "meal credited before prey lifecycle ended"
                );
            } else {
                break;
            }
        }
        assert!(secured && feeding && s.food.is_none());
        assert_eq!(s.care.meals, start_meals + 1);
        assert!(s.care.trust > trust);
        assert!(
            spider_walked > 100. && prey_walked > 4.,
            "prey or predator did not actually move"
        );
        assert!(
            contact_dist < 48.,
            "capture happened without physical contact"
        );
        if species == Species::Wolf {
            assert!(stages.contains(&HuntStage::Chase));
        } else {
            assert!(stages.contains(&HuntStage::Stalk) && stages.contains(&HuntStage::Pounce));
        }
        assert!(stages.contains(&HuntStage::Secure) && stages.contains(&HuntStage::Feed));
        println!("{species:?}: hunt stages={stages:?}, time {time:.2}s, spider path {spider_walked:.1}px, prey path {prey_walked:.1}px, first capture distance {contact_dist:.2}px");
    }
}

#[test]
fn darwin_uses_real_adhesive_capture_and_wraps_before_feeding() {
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
    let hub = s.threads.hub();
    let (a, b, _, _) = s
        .threads
        .web_lines()
        .find(|(a, b, _, capture)| {
            *capture && (*a - *b).len() > 7. && ((*a + *b) * 0.5 - hub).len() > 35.
        })
        .unwrap();
    let click = a.lerp(b, 0.4);
    assert!(s.offer_food_at(B, click));
    let mut stages = Vec::new();
    let mut prev = None;
    let (mut signal, mut wrap_peak, mut feed_before_wrap) = (false, 0f32, false);
    let mut time = 0.;
    let meals = s.care.meals;
    for _ in 0..7200 {
        s.tick(DT, FAR, B);
        time += DT;
        if let Some(f) = s.food.as_ref() {
            if prev != Some(f.stage) {
                stages.push(f.stage);
                prev = Some(f.stage);
            }
            signal |= s.threads.prey_signal().is_some();
            assert!(f.wrap_progress.is_finite() && (0.0..=1.0).contains(&f.wrap_progress));
            wrap_peak = wrap_peak.max(f.wrap_progress);
            if f.stage == HuntStage::Feed && wrap_peak < 0.95 {
                feed_before_wrap = true;
            }
            assert_eq!(s.care.meals, meals);
        } else {
            break;
        }
    }
    assert!(signal, "no physical adhesive prey signal");
    assert!(
        stages.contains(&HuntStage::Snared)
            && stages.contains(&HuntStage::Secure)
            && stages.contains(&HuntStage::Wrap)
            && stages.contains(&HuntStage::Feed)
    );
    assert!(wrap_peak > 0.95 && !feed_before_wrap);
    assert!(s.food.is_none() && s.care.meals == meals + 1);
    println!(
        "Darwin: stages={stages:?}, actual wrapping progress={wrap_peak:.2}, meal after {time:.2}s"
    );
}

#[test]
fn swept_adhesive_contact_distinguishes_near_miss_and_secure_requires_contact() {
    use sim::web_physics::{Corner, WebPhysics};
    let mut w = WebPhysics::new(B.center(), Species::DarwinBark);
    w.reset_corner(B, Corner::TopRight, Species::DarwinBark);
    while let Some(t) = w.next_target() {
        assert!(w.advance_at(t));
    }
    for _ in 0..120 {
        w.tick(DT, FAR);
    }
    assert!(w.prey_impact(FAR, FAR + V::new(15., 0.)).is_none());
    let (a, b, _, _) = w
        .web_lines()
        .find(|(a, b, _, capture)| *capture && (*a - *b).len() > 7.)
        .unwrap();
    let contact = a.lerp(b, 0.45);
    let normal = (b - a).norm().rot(std::f32::consts::FRAC_PI_2);
    let grip = w
        .prey_impact(contact + normal * 6., contact - normal * 6.)
        .expect("swept actual intersecting prey must stick");
    let p = w.prey_position(grip).expect("attached actual silk");
    assert!((p - contact).len() < 10.);
    assert!(
        !w.secure_prey(grip, p + V::new(80., 80.)),
        "virtual prey secured remotely"
    );
    assert!(w.struggle_gripped(grip, 0.8, 0.7));
    for _ in 0..20 {
        w.tick(DT, FAR);
    }
    let p = w.prey_position(grip).unwrap();
    assert!(w.secure_prey(grip, p + V::new(2., 0.)));
    assert!(
        !w.struggle_gripped(grip, 1., 0.8),
        "secured prey continues struggling"
    );
    w.release_prey(grip);
    assert!(
        w.prey_position(grip).is_none(),
        "released handle remains attached"
    );
}

#[test]
fn slow_tangential_virtual_brush_differs_from_sudden_scare_and_recovers() {
    for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
        let mut s = Spider::new(B, FAR);
        s.set_species(species, B);
        s.set_web_enabled(false);
        s.set_tease(true);
        s.nudge(B.center(), B);
        let radius = 42.;
        let initial = s.pos + V::new(radius, 0.);
        s.reset_cursor_sample(initial);
        let (mut brush, mut scare_during_gentle, mut max_brush) = (false, false, 0f32);
        for i in 0..90 {
            let angle = i as f32 * DT * 1.3;
            let cursor = s.pos + V::new(angle.cos() * radius, angle.sin() * radius);
            s.tick(DT, cursor, B);
            brush |= s.gesture == Gesture::Brush;
            scare_during_gentle |= s.gesture == Gesture::Scare;
            if s.gesture == Gesture::Brush {
                max_brush = max_brush.max(s.gesture_strength);
            }
            assert!(s.gesture_strength.is_finite() && (0.0..=1.0).contains(&s.gesture_strength));
        }
        assert!(
            brush && max_brush > 0.1,
            "gentle tangential stroke was not recognized: {species:?}"
        );
        assert!(
            !scare_during_gentle,
            "gentle stroke falsely marked threat: {species:?}"
        );
        s.reset_cursor_sample(FAR);
        let danger = s.pos;
        let mut frightened = false;
        let mut fleeing = false;
        let mut max_scare = 0f32;
        for _ in 0..60 {
            s.tick(DT, danger, B);
            if s.gesture == Gesture::Scare {
                frightened = true;
                max_scare = max_scare.max(s.gesture_strength);
            }
            fleeing |= s.mode == Mode::Flee;
        }
        assert!(
            frightened && fleeing,
            "sudden close motion failed defensive reflex"
        );
        assert!(max_scare > 0.15);
        s.reset_cursor_sample(FAR);
        for _ in 0..600 {
            s.tick(DT, FAR, B);
        }
        assert_eq!(s.gesture, Gesture::None);
        assert!(s.gesture_strength < 0.05);
        assert!(s.touch_point.is_none());
        assert_ne!(s.mode, Mode::Flee);
        s.set_tease(false);
        let initial = s.pos + V::new(radius, 0.);
        s.reset_cursor_sample(initial);
        for i in 0..60 {
            let angle = i as f32 * DT * 1.3;
            s.tick(
                DT,
                s.pos + V::new(angle.cos() * radius, angle.sin() * radius),
                B,
            );
            assert!(!matches!(s.gesture, Gesture::Brush | Gesture::Play));
        }
        println!("{species:?} gentle brush strength={max_brush:.2}, abrupt scare={max_scare:.2}, cooldown clear");
    }
}

#[test]
fn slow_approach_is_play_not_a_scare() {
    let mut s = Spider::new(B, FAR);
    s.set_species(Species::Jumping, B);
    s.set_web_enabled(false);
    s.set_tease(true);
    s.nudge(B.center(), B);
    s.reset_cursor_sample(s.pos + V::new(-155., 0.));
    let mut playful = false;
    let mut strength = 0f32;
    for i in 0..100 {
        let distance = (155. - i as f32 * 0.65).max(82.);
        let cursor = s.pos + V::new(-distance, 0.);
        s.tick(DT, cursor, B);
        if s.gesture == Gesture::Play {
            playful = true;
            strength = strength.max(s.gesture_strength);
        }
        assert_ne!(
            s.gesture,
            Gesture::Scare,
            "deliberately slow inbound cursor falsely scares"
        );
    }
    assert!(playful && strength > 0.1);
    println!("slow approach play strength {strength:.2}");
}

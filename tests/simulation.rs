#[allow(dead_code)]
#[path = "../src/sim.rs"]
mod sim;
use sim::{Bounds, Mode, Species, Spider, V};

const B: Bounds = Bounds {
    left: -1200.,
    top: -300.,
    right: 0.,
    bottom: 650.,
};
const FAR: V = V::new(800., 1200.);
const DT: f32 = 1. / 60.;

#[test]
fn cursor_exactly_on_spider_triggers_escape() {
    let mut s = Spider::new(B, FAR);
    let start = s.pos;
    for _ in 0..24 {
        s.tick(DT, start, B);
    }
    assert!(
        (s.pos - start).len() > 10.,
        "did not flee from exact coincidence"
    );
}

#[test]
fn spider_can_escape_at_each_edge() {
    for v in [
        V::new(1., 0.),
        V::new(-1., 0.),
        V::new(0., 1.),
        V::new(0., -1.),
    ] {
        let mut s = Spider::new(B, FAR);
        s.nudge(B.center() + v * 2000., B);
        let start = s.pos;
        let cursor = start - v * 20.;
        for _ in 0..24 {
            s.tick(DT, cursor, B);
        }
        assert!((s.pos - start).len() > 10., "stayed stuck at edge {v:?}");
    }
}

#[test]
fn disabling_web_mid_weave_stops_progress() {
    let mut s = Spider::new(B, FAR);
    s.nudge(s.web, B);
    s.rebuild(B);
    for _ in 0..3600 {
        s.tick(DT, FAR, B);
        if s.mode == Mode::Weave && s.silk > 0. {
            break;
        }
    }
    assert_eq!(s.mode, Mode::Weave);
    let before = s.silk;
    assert!(before > 0.);
    s.web_enabled = false;
    for _ in 0..120 {
        s.tick(DT, FAR, B);
    }
    assert!(s.silk <= before + 0.00001);
    assert!(!matches!(s.mode, Mode::Weave | Mode::Returning));
}

#[test]
fn resize_and_nudge_replant_without_stretching() {
    let mut s = Spider::new(B, FAR);
    for (size, expected) in [(0., 0.6), (999., 1.7), (1., 1.)] {
        s.resize(size);
        assert_eq!(s.size, expected);
        s.nudge(V::new(-9999., 9999.), B);
        let want = B.clamp(V::new(-9999., 9999.), 80. * expected);
        assert!((s.pos - want).len() < 0.01);
        for (i, leg) in s.legs.iter().enumerate() {
            assert!((leg.foot - s.world(s.leg_rest(i))).len() < 0.01);
            assert_eq!(leg.progress, 1.);
        }
    }
}

#[test]
fn stalk_then_pounce_on_a_stationary_pointer() {
    let start = Spider::new(B, FAR).pos;
    let cursor = start + V::new(-95., 0.);
    let mut s = Spider::new(B, cursor);
    let (mut stalk, mut pounce) = (false, false);
    for _ in 0..180 {
        s.tick(DT, cursor, B);
        stalk |= s.mode == Mode::Stalk;
        pounce |= stalk && s.mode == Mode::Pounce;
    }
    assert!(stalk && pounce);
}

#[test]
fn tiny_monitor_smaller_than_leg_margin_collapses_to_center() {
    let tiny = Bounds {
        left: -333.,
        top: -120.,
        right: -313.,
        bottom: -112.,
    };
    let mut s = Spider::new(tiny, FAR);
    s.resize(1.7);
    for _ in 0..120 {
        s.tick(DT, FAR, tiny);
    }
    assert!((s.pos - tiny.center()).len() < 0.01);
}

#[test]
fn switching_species_replants_during_weaving_and_restores_motion() {
    let mut s = Spider::new(B, FAR);
    s.set_species(Species::DarwinBark, B);
    s.nudge(s.web, B);
    s.rebuild(B);
    for _ in 0..3600 {
        s.tick(DT, FAR, B);
        if s.mode == Mode::Weave && s.silk > 0. {
            break;
        }
    }
    assert!(s.silk > 0., "Darwin bark should weave");
    let old = s.leg_rest(0);
    s.set_species(Species::Jumping, B);
    assert!(
        (old - s.leg_rest(0)).len() > 0.1,
        "species need distinct morphology"
    );
    assert!(!matches!(s.mode, Mode::Weave | Mode::Returning));
    assert_eq!(s.silk, 0.);
    for (i, leg) in s.legs.iter().enumerate() {
        assert!((leg.foot - s.world(s.leg_rest(i))).len() < 0.01);
        assert_eq!(leg.progress, 1.);
    }
    for _ in 0..1800 {
        s.tick(DT, FAR, B);
    }
    assert_eq!(s.silk, 0.);
}

#[test]
fn jumping_does_not_build_orb_web_even_on_rebuild() {
    let mut s = Spider::new(B, FAR);
    s.set_species(Species::Jumping, B);
    s.rebuild(B);
    for _ in 0..4200 {
        s.tick(DT, FAR, B);
        assert_eq!(s.silk, 0.);
        assert_ne!(s.mode, Mode::Weave);
    }
}

#[test]
fn all_species_have_finite_bounded_legs_and_recover_lift() {
    for species in [Species::Wolf, Species::DarwinBark, Species::Jumping] {
        let mut s = Spider::new(B, FAR);
        s.set_species(species, B);
        s.set_tease(true);
        for i in 0..3000 {
            let cursor = V::new(
                -600. + (i as f32 * 0.013).cos() * 520.,
                150. + (i as f32 * 0.019).sin() * 350.,
            );
            s.tick(DT, cursor, B);
            assert!(s.heading.is_finite() && s.pos.x.is_finite() && s.pos.y.is_finite());
            assert!(s.lift.is_finite() && (0.0..=1.0).contains(&s.lift));
            for leg in &s.legs {
                assert!(leg.foot.x.is_finite() && leg.foot.y.is_finite());
                assert!((leg.foot - s.pos).len() < 200. * s.size);
                assert!((0.0..=1.0).contains(&leg.progress));
            }
        }
        s.set_tease(false);
        for _ in 0..240 {
            s.tick(DT, FAR, B);
        }
        assert!(s.lift < 0.001, "lift failed to return to the ground");
    }
}

#[test]
fn disabling_tease_does_not_disable_normal_motion() {
    let mut s = Spider::new(B, FAR);
    s.set_species(Species::Jumping, B);
    s.set_tease(false);
    assert!(!s.tease);
    let start = s.pos;
    for _ in 0..1200 {
        let cursor = s.pos + V::new(-100., 0.);
        s.tick(DT, cursor, B);
        assert_ne!(s.mode, Mode::Pounce, "passive spider lunged at pointer");
    }
    assert!((s.pos - start).len() > 1., "passive spider stopped moving");
    s.set_tease(true);
    assert!(s.tease);
}

#[test]
fn teasing_is_occasional_not_a_permanent_attack_loop() {
    let mut s = Spider::new(B, FAR);
    s.set_species(Species::Jumping, B);
    s.set_tease(true);
    let cursor = s.pos + V::new(-95., 0.);
    let mut previous = s.mode;
    let mut attacks = 0usize;
    let mut frames_in_air = 0usize;
    for _ in 0..3600 {
        s.tick(DT, cursor, B);
        if s.mode == Mode::Pounce && previous != Mode::Pounce {
            attacks += 1;
        }
        if s.lift > 0.1 {
            frames_in_air += 1;
        }
        previous = s.mode;
    }
    assert!(attacks < 12, "too frequent: {attacks} lunges in a minute");
    assert!(
        frames_in_air < 600,
        "airborne more than one sixth of the time"
    );
}

#[test]
fn care_roundtrip_preserves_stats_and_bounded_history() {
    use sim::care::Care;
    let mut c = Care::new();
    let trust = c.trust;
    let hunger = c.hunger;
    c.fed();
    assert!(c.trust > trust, "earned trust should rise");
    assert!(c.hunger < hunger, "feeding should satisfy hunger");
    c.startled(1.);
    for _ in 0..7200 {
        c.tick(1., 1000., 0.);
    }
    assert!(c.history().len() <= 120 && !c.history().is_empty());
    let round = Care::restore(&c.serialize());
    assert!((c.trust - round.trust).abs() < 0.01);
    assert!((c.hunger - round.hunger).abs() < 0.01);
    assert!((c.stress - round.stress).abs() < 0.01);
    assert_eq!(c.meals, round.meals);
    assert_eq!(c.history().len(), round.history().len());
    let malformed = Care::restore("bad data");
    for v in [
        round.trust,
        round.hunger,
        round.stress,
        malformed.trust,
        malformed.hunger,
        malformed.stress,
    ] {
        assert!(v.is_finite() && (0.0..=100.).contains(&v));
    }
}

#[test]
fn real_silk_requires_reaching_attachment_and_has_physical_endpoints() {
    let mut s = Spider::new(B, FAR);
    s.set_species(Species::DarwinBark, B);
    s.rebuild(B);
    let target = s.threads.next_target().expect("needs an anchor");
    let before = s.threads.progress();
    assert!(!s.threads.advance_at(target + V::new(100., 100.)));
    assert_eq!(s.threads.progress(), before);
    assert!(s.threads.advance_at(target));
    assert!(s.threads.progress() > before);
    for _ in 0..1000 {
        if let Some(target) = s.threads.next_target() {
            assert!(s.threads.advance_at(target));
        } else {
            break;
        }
    }
    assert!(s.threads.complete());
    let endpoints: Vec<_> = s.threads.segments().collect();
    assert!(endpoints.len() > 12);
    for (a, b, tension) in endpoints {
        for p in [a, b] {
            assert!(p.x.is_finite() && p.y.is_finite());
            let center = s.threads.surface_center();
            assert!((p.x - center.x).abs() < 192.01 && (p.y - center.y).abs() < 192.01);
        }
        assert!(tension.is_finite() && (0.0..=1.).contains(&tension));
        assert!((a - b).len() > 0.01);
    }
}

#[test]
fn orb_web_has_drag_feedback_and_recovers_after_release() {
    let mut s = Spider::new(B, FAR);
    s.set_species(Species::DarwinBark, B);
    s.rebuild(B);
    for _ in 0..1000 {
        if let Some(t) = s.threads.next_target() {
            s.threads.advance_at(t);
        } else {
            break;
        }
    }
    assert!(s.threads.complete());
    let before: Vec<_> = s.threads.segments().collect();
    let (a, b, _) = before
        .iter()
        .copied()
        .find(|(a, b, _)| ((*a + *b) * 0.5 - s.web).len() < 75. && (*a - *b).len() > 8.)
        .expect("interior segment");
    let p = (a + b) * 0.5;
    assert!(s.threads.grab(p));
    s.threads.drag(p + V::new(18., 24.));
    for _ in 0..6 {
        s.threads.tick(DT, FAR);
    }
    let after: Vec<_> = s.threads.segments().collect();
    assert!(
        after.len() != before.len()
            || after
                .iter()
                .zip(&before)
                .any(|((a, b, _), (x, y, _))| (*a - *x).len() + (*b - *y).len() > 0.1)
    );
    s.threads.release();
    for _ in 0..300 {
        s.threads.tick(DT, FAR);
    }
    if s.threads.has_damage() {
        s.threads.begin_repair();
        for _ in 0..2000 {
            if let Some(t) = s.threads.next_target() {
                s.threads.advance_at(t);
            } else {
                break;
            }
        }
        assert!(!s.threads.has_damage());
    }
    assert!(s.threads.segments().all(|(a, b, t)| a.x.is_finite()
        && a.y.is_finite()
        && b.x.is_finite()
        && b.y.is_finite()
        && t.is_finite()));
}

#[test]
fn feeding_requires_reaching_food_and_chewing_to_gain_trust() {
    let mut s = Spider::new(B, FAR);
    s.set_tease(false);
    let trust = s.care.trust;
    let meals = s.care.meals;
    let hunger = s.care.hunger;
    assert!(s.offer_food(B, B.center()));
    let target = s.food.as_ref().expect("food visible").pos;
    assert_eq!(s.care.meals, meals);
    assert_eq!(s.care.trust, trust);
    let mut near = false;
    let mut chewing = false;
    for _ in 0..1800 {
        s.tick(DT, FAR, B);
        if let Some(f) = s.food.as_ref() {
            assert!(f.phase.is_finite() && (0.0..=1.).contains(&f.phase));
            if (s.pos - target).len() < 40. {
                near = true;
            }
            if f.phase > 0.1 {
                chewing = true;
            }
        } else {
            break;
        }
    }
    assert!(near && chewing);
    assert!(s.food.is_none());
    assert_eq!(s.care.meals, meals + 1);
    assert!(s.care.trust > trust);
    assert!(s.care.hunger < hunger);
}

#[test]
fn swing_tether_bounded_and_landing_clears_it() {
    for species in [Species::Wolf, Species::DarwinBark, Species::Jumping] {
        let mut s = Spider::new(B, FAR);
        s.set_species(species, B);
        s.nudge(B.center(), B);
        assert!(s.start_swing(B));
        assert_eq!(s.mode, Mode::Swing);
        let mut seen = false;
        for _ in 0..360 {
            s.tick(DT, FAR, B);
            assert!(s.pos.x.is_finite() && s.pos.y.is_finite());
            if let Some(anchor) = s.tether {
                seen = true;
                assert!(anchor.x.is_finite() && anchor.y.is_finite());
                assert!((s.pos - anchor).len() <= 140.);
            }
            assert!(
                s.pos.x >= B.left && s.pos.x <= B.right && s.pos.y >= B.top && s.pos.y <= B.bottom
            );
        }
        assert!(seen);
        assert_ne!(s.mode, Mode::Swing);
        assert!(s.tether.is_none());
    }
}

#[test]
fn darwin_web_finishes_by_walking_to_each_knot() {
    let mut s = Spider::new(B, FAR);
    s.set_species(Species::DarwinBark, B);
    s.set_tease(false);
    s.nudge(B.center(), B);
    s.rebuild(B);
    let first = s.threads.next_target().unwrap();
    assert!((first - s.pos).len() > 8.);
    let before = s.threads.progress();
    for _ in 0..5 {
        s.tick(DT, FAR, B);
    }
    assert_eq!(
        s.threads.progress(),
        before,
        "web should not advance while far from its next knot"
    );
    let mut walked = 0.;
    let mut prev = s.pos;
    for _ in 0..18000 {
        s.tick(DT, FAR, B);
        walked += (s.pos - prev).len();
        prev = s.pos;
        if s.threads.complete() {
            break;
        }
    }
    assert!(s.threads.complete());
    assert!(walked > 1000., "completed physical web without walking");
}

const USER_SCREEN: Bounds = Bounds {
    left: 0.,
    top: 0.,
    right: 1536.,
    bottom: 864.,
};

#[test]
fn switching_from_disabled_wolf_enables_darwin_and_weaves_with_cursor_at_hub() {
    let b = USER_SCREEN;
    let mut s = Spider::new(b, FAR);
    s.resize(1.5);
    s.set_species(Species::Wolf, b);
    s.set_web_enabled(false);
    s.set_species(Species::DarwinBark, b);
    assert!(
        s.web_enabled,
        "Darwin must enable orb webs when Wolf web setting was disabled"
    );
    let hub = s.web;
    let mut last_progress = 0.;
    let mut attach_seen = false;
    for _ in 0..14400 {
        s.tick(DT, hub, b);
        assert!(s.silk + 0.00001 >= last_progress);
        last_progress = s.silk;
        assert!(s.attaching.is_finite() && (0.0..=1.0).contains(&s.attaching));
        attach_seen |= s.attaching > 0.2;
        if s.threads.complete() {
            break;
        }
    }
    assert!(attach_seen, "visible silk attachment animation missing");
    assert!(
        s.threads.complete(),
        "cursor at hub prevented web: {}",
        s.silk
    );
    assert!(s.silk > 0.99);
    assert!(s.threads.segments().count() > 100);
}

#[test]
fn darwin_weave_remains_connected_under_movement_and_play_line() {
    let b = USER_SCREEN;
    let mut s = Spider::new(b, FAR);
    s.resize(1.5);
    s.set_species(Species::DarwinBark, b);
    let hub = s.web;
    let mut last_progress = 0.;
    let mut last = s.pos;
    let mut last_heading = s.heading;
    for i in 0..14400 {
        let pointer = hub
            + V::new(
                54. * (i as f32 * 0.017).sin(),
                42. * (i as f32 * 0.013).cos(),
            );
        s.set_play_line(Some(pointer));
        s.tick(DT, pointer, b);
        assert!(s.silk + 0.00001 >= last_progress);
        assert!((s.pos - last).len() < 20., "body jumped discontinuously");
        let turn = (s.heading - last_heading + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        assert!(
            turn.is_finite() && turn.abs() < 1.0,
            "body snapped to heading"
        );
        assert!(s.body_sway.is_finite());
        last = s.pos;
        last_heading = s.heading;
        last_progress = s.silk;
        if s.threads.complete() {
            break;
        }
    }
    assert!(
        s.threads.complete(),
        "moving nearby pointer stalled physical construction: {}",
        s.silk
    );
    s.set_tease(false);
    assert!(s.play_line.is_none());
}

#[test]
fn clicked_food_spawns_at_exact_point_and_spider_walks_to_eat() {
    let b = USER_SCREEN;
    let mut s = Spider::new(b, FAR);
    s.resize(1.5);
    s.set_tease(false);
    let point = V::new(420., 345.);
    let before = s.pos;
    assert!((point - before).len() > 400.);
    let meals = s.care.meals;
    assert!(s.offer_food_at(b, point));
    assert!((s.food.as_ref().unwrap().pos - point).len() < 0.001);
    assert_eq!(s.care.meals, meals);
    assert!(!s.offer_food_at(b, b.center()), "only one food at a time");
    let mut prev = s.pos;
    let mut walked = 0.;
    for _ in 0..7200 {
        s.tick(DT, FAR, b);
        let d = (s.pos - prev).len();
        assert!(d < 20., "teleport");
        walked += d;
        prev = s.pos;
        if s.food.is_none() {
            break;
        }
    }
    assert!(s.food.is_none());
    assert!(walked > 400.);
    assert!((s.pos - point).len() < 50.);
    assert_eq!(s.care.meals, meals + 1);
}

#[test]
fn corner_food_is_clamped_only_by_a_small_visual_margin_and_reachable() {
    let mut s = Spider::new(B, FAR);
    s.resize(1.5);
    s.set_tease(false);
    let point = V::new(B.left + 1., B.top + 1.);
    assert!(s.offer_food_at(B, point));
    let food = s.food.as_ref().unwrap().pos;
    assert!((food.x - point.x).abs() <= 8. && (food.y - point.y).abs() <= 8.);
    assert!(food.x >= B.left && food.y >= B.top);
    for _ in 0..10800 {
        s.tick(DT, FAR, B);
        if s.food.is_none() {
            break;
        }
    }
    assert!(s.food.is_none(), "edge food was never reached");
    assert!((s.pos - food).len() < 50.);
}

#[test]
fn fixed_corner_rebuild_stays_put_and_auto_web_rotates() {
    use sim::web_physics::Corner;
    let mut s = Spider::new(USER_SCREEN, FAR);
    s.set_species(Species::DarwinBark, USER_SCREEN);
    s.set_web_corner(USER_SCREEN, Some(Corner::TopLeft), FAR);
    let top_left = s.web;
    assert!(!s.web_auto);
    assert_eq!(s.web_corner, Corner::TopLeft);
    s.rebuild(USER_SCREEN);
    assert_eq!(s.web_corner, Corner::TopLeft);
    assert!(
        (s.web - top_left).len() < 100.,
        "hub may vary, but must stay in the chosen corner"
    );
    assert!(s.web.x < USER_SCREEN.center().x && s.web.y < USER_SCREEN.center().y);
    s.set_web_corner(USER_SCREEN, None, FAR);
    assert!(s.web_auto);
    let corner = s.web_corner;
    s.rebuild(USER_SCREEN);
    assert_ne!(s.web_corner, corner);
}

#[test]
fn every_screen_corner_web_has_two_distinct_wall_supports_within_overlay() {
    use sim::web_physics::Corner;
    for b in [B, USER_SCREEN] {
        for corner in [
            Corner::TopLeft,
            Corner::TopRight,
            Corner::BottomLeft,
            Corner::BottomRight,
        ] {
            let mut s = Spider::new(b, FAR);
            s.resize(1.5);
            s.set_species(Species::DarwinBark, b);
            s.set_web_corner(b, Some(corner), FAR);
            for _ in 0..2000 {
                if let Some(t) = s.threads.next_target() {
                    assert!(s.threads.advance_at(t));
                } else {
                    break;
                }
            }
            assert!(s.threads.complete());
            let rows: Vec<_> = s.threads.segments().collect();
            let x_edge = match corner {
                Corner::TopLeft | Corner::BottomLeft => b.left,
                _ => b.right,
            };
            let y_edge = match corner {
                Corner::TopLeft | Corner::TopRight => b.top,
                _ => b.bottom,
            };
            let center = s.threads.surface_center();
            let mut vertical = false;
            let mut horizontal = false;
            for (a, c, _) in rows {
                for p in [a, c] {
                    assert!(
                        p.x >= b.left - 0.01
                            && p.x <= b.right + 0.01
                            && p.y >= b.top - 0.01
                            && p.y <= b.bottom + 0.01
                    );
                    assert!(
                        (p.x - center.x).abs() < 192.01 && (p.y - center.y).abs() < 192.01,
                        "thread cropped by 384 surface"
                    );
                    vertical |= (p.x - x_edge).abs() < 12.;
                    horizontal |= (p.y - y_edge).abs() < 12.;
                }
            }
            assert!(
                vertical && horizontal,
                "corner {corner:?} lacks anchors along both adjacent screen sides"
            );
            assert!((s.web - s.threads.hub()).len() < 0.01);
        }
    }
}

#[test]
fn successive_amended_web_rebuilds_vary_physical_layout_at_same_corner() {
    use sim::web_physics::Corner;
    let b = USER_SCREEN;
    let mut s = Spider::new(b, FAR);
    s.resize(1.5);
    s.set_species(Species::DarwinBark, b);
    s.set_web_corner(b, Some(Corner::TopLeft), FAR);
    let mut layouts = Vec::new();
    for _ in 0..4 {
        s.rebuild(b);
        assert!(!s.web_auto);
        assert_eq!(s.web_corner, Corner::TopLeft);
        for _ in 0..2000 {
            if let Some(t) = s.threads.next_target() {
                assert!(s.threads.advance_at(t));
            } else {
                break;
            }
        }
        assert!(s.threads.complete());
        let center = s.threads.surface_center();
        let hub = s.threads.hub();
        assert!(hub.x.is_finite() && hub.y.is_finite());
        let mut endpoints = Vec::new();
        let (mut left, mut top) = (false, false);
        for (a, c, _) in s.threads.segments() {
            for p in [a, c] {
                assert!(
                    p.x >= b.left - 0.01
                        && p.x <= b.right + 0.01
                        && p.y >= b.top - 0.01
                        && p.y <= b.bottom + 0.01
                );
                assert!((p.x - center.x).abs() <= 192.01 && (p.y - center.y).abs() <= 192.01);
                left |= (p.x - b.left).abs() <= 12.;
                top |= (p.y - b.top).abs() <= 12.;
            }
            let keys = |v: V| ((v.x * 2.).round() as i32, (v.y * 2.).round() as i32);
            let (a, c) = (keys(a), keys(c));
            endpoints.push(if a < c { (a, c) } else { (c, a) });
        }
        assert!(left && top && endpoints.len() > 100);
        endpoints.sort_unstable();
        assert!(
            layouts.iter().all(|old| old != &endpoints),
            "same corner rebuilt with identical physical network"
        );
        layouts.push(endpoints);
    }
}

#[test]
fn successive_corner_patterns_complete_by_walking_instead_of_only_time() {
    use sim::web_physics::Corner;
    let b = USER_SCREEN;
    let mut s = Spider::new(b, FAR);
    s.resize(1.5);
    s.set_species(Species::DarwinBark, b);
    s.set_web_corner(b, Some(Corner::BottomRight), FAR);
    s.set_tease(false);
    let mut hubs: Vec<V> = Vec::new();
    for _ in 0..3 {
        s.rebuild(b);
        let hub = s.web;
        hubs.push(hub);
        let mut walked = 0.;
        let mut last = s.pos;
        for _ in 0..24000 {
            s.tick(DT, FAR, b);
            let d = (s.pos - last).len();
            assert!(d < 20.);
            walked += d;
            last = s.pos;
            if s.threads.complete() {
                break;
            }
        }
        assert!(s.threads.complete(), "pattern stalled at {}", s.silk);
        assert!(walked > 1200., "physical path did not get traversed");
    }
    assert!(
        hubs.windows(2).all(|w| (w[1] - w[0]).len() > 0.1),
        "successive hub offsets don't vary"
    );
}

//! Visual-motion and interaction regressions. All test frames are offscreen.
#[allow(dead_code)]
#[path = "../src/render.rs"]
mod render;
#[allow(dead_code)]
#[path = "../src/sim.rs"]
mod sim;
use sim::{Bounds, Mode, Species, Spider, V};

const B: Bounds = Bounds {
    left: 0.,
    top: 0.,
    right: 1536.,
    bottom: 864.,
};
const DT: f32 = 1. / 60.;
const FAR: V = V::new(-800., -800.);

#[derive(Debug, Clone, Copy)]
struct ImageStats {
    center: V,
    opaque: usize,
    edge: usize,
}
fn stats(img: &[u32]) -> ImageStats {
    let size = render::SIZE as usize;
    let (mut x, mut y, mut count, mut edge) = (0f32, 0f32, 0usize, 0usize);
    for (i, p) in img.iter().enumerate() {
        if p >> 24 >= 192 {
            let (px, py) = (i % size, i / size);
            x += px as f32;
            y += py as f32;
            count += 1;
            if px == 0 || py == 0 || px == size - 1 || py == size - 1 {
                edge += 1;
            }
        }
    }
    let n = count.max(1) as f32;
    ImageStats {
        center: V::new(x / n, y / n),
        opaque: count,
        edge,
    }
}
fn check_transition(
    a: ImageStats,
    b: ImageStats,
    species: Species,
    step: usize,
    max_center: &mut f32,
    max_area: &mut f32,
) {
    let d = (a.center - b.center).len();
    let ratio = (a.opaque as f32 - b.opaque as f32).abs() / a.opaque.max(b.opaque).max(1) as f32;
    *max_center = (*max_center).max(d);
    *max_area = (*max_area).max(ratio);
    assert!(
        b.opaque > 250,
        "missing mesh pixels: {species:?} frame {step}"
    );
    assert_eq!(
        b.edge, 0,
        "actual opaque mesh clipped: {species:?} frame {step}"
    );
    assert!(
        d < 14.,
        "abrupt silhouette centroid change: {species:?} frame {step}, {d}"
    );
    assert!(
        ratio < 0.35,
        "abrupt mesh silhouette area change: {species:?} frame {step}, {ratio}"
    );
}

#[test]
fn actual_mesh_frames_keep_smooth_silhouette_during_heading_change_and_gait() {
    for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
        let mut s = Spider::new(B, FAR);
        s.set_species(species, B);
        s.resize(1.7);
        s.set_web_enabled(false);
        s.set_tease(true);
        s.nudge(B.center(), B);
        assert!(s.offer_food_at(B, B.center() + V::new(-320., 90.))); // guaranteed walking bout; no synthetic movement
        let mut prev = stats(&render::spider(&s));
        let (mut md, mut ma) = (0., 0.);
        let mut moved = 0.;
        let mut last = s.pos;
        for i in 0..180 {
            // Move the target in a changing arc, rather than forcing a discontinuous heading.
            let cursor = B.center()
                + V::new(
                    (i as f32 * 0.023).cos() * 145.,
                    (i as f32 * 0.023).sin() * 145.,
                );
            s.tick(DT, cursor, B);
            let d = (s.pos - last).len();
            assert!(d < 18., "teleport {species:?} frame {i}: {d}");
            moved += d;
            last = s.pos;
            let next = stats(&render::spider(&s));
            check_transition(prev, next, species, i, &mut md, &mut ma);
            prev = next;
        }
        assert!(moved > 5.);
        println!("{species:?}: peak consecutive centroid shift {md:.2}px, opaque area change {:.1}%, movement {moved:.1}px", ma*100.);
    }
}

#[test]
fn jump_and_landing_keep_actual_render_nonempty_and_continuous() {
    let target = Spider::new(B, V::default()).pos + V::new(-100., 0.);
    let mut s = Spider::new(B, target);
    s.set_species(Species::Jumping, B);
    let mut previous = stats(&render::spider(&s));
    let (mut md, mut ma) = (0., 0.);
    let mut lifted = false;
    for i in 0..360 {
        s.tick(DT, target, B);
        let next = stats(&render::spider(&s));
        check_transition(previous, next, Species::Jumping, i, &mut md, &mut ma);
        previous = next;
        lifted |= s.lift > 0.1;
        if lifted && s.lift <= 0.001 && s.mode != Mode::Pounce {
            break;
        }
    }
    assert!(lifted, "test scene did not exercise an actual jump");
    assert!(s.lift <= 0.001);
    println!(
        "Jump/landing peak centroid change {md:.2}px, area change {:.1}%",
        ma * 100.
    );
}

#[test]
fn full_swing_arc_keeps_mesh_pose_and_world_position_continuous() {
    for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
        let mut s = Spider::new(B, FAR);
        s.set_species(species, B);
        s.resize(1.5);
        s.set_tease(false);
        s.nudge(B.center(), B);
        let mut prev = stats(&render::spider(&s));
        let mut last = s.pos;
        let mut heading = s.heading;
        assert!(s.start_swing(B));
        let anchor = s.tether.expect("swing anchor");
        let length = (s.pos - anchor).len();
        let (mut md, mut ma, mut maxmove, mut maxturn) = (0., 0., 0f32, 0f32);
        let mut airborne = 0;
        let mut duration = 0.;
        for i in 0..480 {
            s.tick(DT, FAR, B);
            let pixels = render::spider(&s);
            let image = stats(&pixels);
            check_transition(prev, image, species, i, &mut md, &mut ma);
            prev = image;
            let movement = (s.pos - last).len();
            maxmove = maxmove.max(movement);
            last = s.pos;
            assert!(
                movement < 18.,
                "world teleport during swing or landing: {species:?} frame {i}, {movement}"
            );
            let turn = (s.heading - heading + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            maxturn = maxturn.max(turn.abs());
            heading = s.heading;
            assert!(
                turn.abs() < 0.65,
                "heading snapped/geometry flipped: {species:?} frame {i}, {turn}"
            );
            if let Some(p) = s.tether {
                airborne += 1;
                let half = render::SIZE as f32 / 2.;
                let a = V::new(half, half) + (p - s.pos);
                if a.x > 2.
                    && a.y > 2.
                    && a.x < render::SIZE as f32 - 3.
                    && a.y < render::SIZE as f32 - 3.
                {
                    let x = a.x.round() as usize;
                    let y = a.y.round() as usize;
                    let size = render::SIZE as usize;
                    assert!(
                        (y - 2..=y + 2)
                            .any(|yy| (x - 2..=x + 2).any(|xx| pixels[yy * size + xx] >> 24 > 0)),
                        "missing visible tether at anchor"
                    );
                }
                duration += DT;
                assert!((p - anchor).len() < 5., "anchor jumped mid-swing");
                assert!(
                    ((s.pos - p).len() - length).abs() < 32.,
                    "rope length changed absurdly"
                );
                assert!(s.tether_tension.is_finite() && (0.0..=1.0).contains(&s.tether_tension));
            } else if airborne > 0 && s.lift < 0.001 {
                break;
            }
            for leg in 0..8 {
                assert!(s.foot_lift(leg).is_finite());
            }
        }
        assert!(airborne > 30, "did not exercise full swing");
        assert!(
            md < 2.5 && ma < 0.08,
            "swing image continuity regressed: centroid {md}, area {ma}"
        );
        assert!(s.tether.is_none() && s.mode != Mode::Swing);
        assert!(s.lift < 0.001);
        println!("{species:?}: swing {duration:.2}s; max movement {maxmove:.2}px, turn {:.1}deg, centroid {md:.2}px, area {:.1}%",maxturn.to_degrees(),ma*100.);
    }
}

fn completed_web() -> sim::web_physics::WebPhysics {
    let mut w = sim::web_physics::WebPhysics::new(B.center(), Species::DarwinBark);
    w.reset_corner(B, sim::web_physics::Corner::TopRight, Species::DarwinBark);
    while let Some(target) = w.next_target() {
        assert!(w.advance_at(target));
    }
    for _ in 0..120 {
        w.tick(DT, FAR);
    }
    assert!(w.complete());
    w
}
fn mesh_distance(a: &sim::web_physics::WebPhysics, b: &sim::web_physics::WebPhysics) -> f32 {
    a.segments()
        .zip(b.segments())
        .map(|((x, y, _), (u, v, _))| (x - u).len() + (y - v).len())
        .sum()
}
#[test]
fn actual_silk_hit_testing_and_local_touch_respond_without_blank_desktop_capture() {
    let mut w = completed_web();
    let mut control = w.clone();
    assert!(!w.can_touch(FAR));
    assert!(!w.touch_at(FAR));
    assert!(!w.grab(FAR));
    let hub = w.hub();
    let (a, b, _) = w
        .segments()
        .find(|(a, b, _)| (*a - *b).len() > 16. && ((*a + *b) * 0.5 - hub).len() < 100.)
        .unwrap();
    let p = a.lerp(b, 0.27);
    assert!(w.can_touch(p));
    assert!(w.touch_at(p));
    let (source, strength) = w.disturbance().expect("hit should emit local wave");
    assert!((source - p).len() < 15. && strength > 0.);
    // A single touch creates a wave, never starts drag/capture.
    let far_drag = p + V::new(300., 300.);
    w.drag(far_drag);
    assert!(!w.has_damage());
    for _ in 0..12 {
        w.tick(DT, FAR);
        control.tick(DT, FAR);
    }
    assert!(
        mesh_distance(&w, &control) > 0.01,
        "touch did not move any physical segment"
    );
    assert!(!w.has_damage());
    for _ in 0..360 {
        w.tick(DT, FAR);
    }
    assert!(
        w.disturbance().map(|(_, v)| v < 0.05).unwrap_or(true),
        "touch wave did not decay"
    );
}
#[test]
fn off_midpoint_grab_moves_silk_and_release_produces_recoil() {
    let mut w = completed_web();
    let hub = w.hub();
    let (a, b, _) = w
        .segments()
        .find(|(a, b, _)| (*a - *b).len() > 18. && ((*a + *b) * 0.5 - hub).len() < 110.)
        .unwrap();
    let p = a.lerp(b, 0.2);
    let dir = (b - a).norm().rot(std::f32::consts::FRAC_PI_2);
    assert!(w.can_touch(p));
    assert!(w.grab(p));
    let mut control = w.clone();
    control.release();
    w.drag(p + dir * 14.);
    for _ in 0..30 {
        w.tick(DT, FAR);
        control.tick(DT, FAR);
    }
    let d = mesh_distance(&w, &control);
    assert!(d > 0.1 && !w.has_damage());
    w.release();
    assert!(w.disturbance().map(|(_, v)| v > 0.).unwrap_or(false));
    for _ in 0..360 {
        w.tick(DT, FAR);
        control.tick(DT, FAR);
    }
    assert!(!w.has_damage());
    assert!(
        mesh_distance(&w, &control) < d,
        "released silk did not recoil/settle"
    );
}

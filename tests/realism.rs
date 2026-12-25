//! End-to-end numerical/render checks. No Win32 real pointer activity.
#[allow(dead_code)]
#[path = "../src/render.rs"]
mod render;
#[allow(dead_code)]
#[path = "../src/sim.rs"]
mod sim;

use sim::{Bounds, Mode, Species, Spider, V};

const B: Bounds = Bounds {
    left: -1536.,
    top: -864.,
    right: 0.,
    bottom: 0.,
};
const FAR: V = V::new(1200., 1000.);
const DT: f32 = 1. / 60.;

fn footprint(pixels: &[u32]) -> (usize, usize, usize, usize) {
    let size = render::SIZE as usize;
    let (mut minx, mut miny, mut maxx, mut maxy) = (size, size, 0, 0);
    for (i, p) in pixels.iter().enumerate() {
        if p >> 24 > 192 {
            let (x, y) = (i % size, i / size);
            minx = minx.min(x);
            miny = miny.min(y);
            maxx = maxx.max(x);
            maxy = maxy.max(y);
        }
    }
    (minx, miny, maxx, maxy)
}

#[test]
fn each_species_loads_real_mesh_and_changes_with_live_pose() {
    let mut images = Vec::new();
    for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
        assert!(
            render::model_available(species),
            "species {species:?} silently fell back"
        );
        let mut s = Spider::new(B, FAR);
        s.set_species(species, B);
        s.resize(1.5);
        s.nudge(B.center(), B);
        assert!(s.offer_food_at(B, B.center() + V::new(-320., 90.))); // trigger real walking bout
        let mut previous = render::spider(&s);
        images.push(previous.clone());
        let mut changes = 0;
        let mut last = s.pos;
        let mut walked = 0.;
        for frame in 0..240 {
            s.tick(DT, FAR, B);
            let step = (s.pos - last).len();
            assert!(step < 20.);
            walked += step;
            last = s.pos;
            if frame % 10 == 0 {
                let image = render::spider(&s);
                assert_eq!(image.len(), (render::SIZE * render::SIZE) as usize);
                for &p in &image {
                    let a = p >> 24;
                    for shift in [0, 8, 16] {
                        assert!((p >> shift) & 255 <= a);
                    }
                }
                let (x, y, x2, y2) = footprint(&image);
                assert!(
                    x2 > x
                        && y2 > y
                        && x > 0
                        && y > 0
                        && x2 < render::SIZE as usize - 1
                        && y2 < render::SIZE as usize - 1,
                    "opaque body clipped or missing: {species:?}"
                );
                if image != previous {
                    changes += 1;
                }
                previous = image;
            }
        }
        assert!(walked > 5., "no actual walking bout for {species:?}");
        assert!(changes > 3, "rig looks frozen for {species:?}");
    }
    assert_ne!(images[0], images[1]);
    assert_ne!(images[1], images[2]);
    assert_ne!(images[0], images[2]);
}

#[test]
fn swing_tension_finite_and_clears_after_ground_contact() {
    for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
        let mut s = Spider::new(B, FAR);
        s.set_species(species, B);
        s.nudge(B.center(), B);
        assert!(s.start_swing(B));
        let mut positive = false;
        for _ in 0..720 {
            s.tick(DT, FAR, B);
            assert!(s.tether_tension.is_finite() && (0.0..=1.0).contains(&s.tether_tension));
            positive |= s.tether_tension > 0.05;
            if s.mode != Mode::Swing && s.tether.is_none() {
                break;
            }
        }
        assert!(positive, "missing live tension");
        assert!(s.tether.is_none());
        assert!(s.tether_tension < 0.001);
    }
}

fn built() -> sim::web_physics::WebPhysics {
    let mut w = sim::web_physics::WebPhysics::new(B.center(), Species::DarwinBark);
    w.reset_corner(B, sim::web_physics::Corner::TopRight, Species::DarwinBark);
    while let Some(t) = w.next_target() {
        assert!(w.advance_at(t));
    }
    assert!(w.complete());
    for _ in 0..120 {
        w.tick(DT, FAR);
    }
    w
}
fn distance_sum(a: &sim::web_physics::WebPhysics, b: &sim::web_physics::WebPhysics) -> f32 {
    let aa: Vec<_> = a.segments().collect();
    let bb: Vec<_> = b.segments().collect();
    assert_eq!(aa.len(), bb.len());
    aa.iter()
        .zip(bb.iter())
        .map(|((x, y, _), (u, v, _))| (*x - *u).len() + (*y - *v).len())
        .sum()
}

#[test]
fn spider_load_deforms_real_network_and_releases_without_moving_wall_pin() {
    let mut unloaded = built();
    let mut loaded = unloaded.clone();
    let hub = loaded.hub();
    let point = loaded
        .nearest_support(hub, 25.)
        .expect("actual silk near hub");
    let edge = loaded
        .segments()
        .flat_map(|(a, b, _)| [a, b])
        .find_map(|p| loaded.nearest_anchor(p, 2.))
        .expect("wall pin");
    loaded.set_spider_load(Some((point, 0.65)));
    for _ in 0..180 {
        loaded.tick(DT, FAR);
        unloaded.tick(DT, FAR);
    }
    assert!(
        !loaded.has_damage(),
        "ordinary body weight tears its own web"
    );
    let displaced = distance_sum(&loaded, &unloaded);
    assert!(displaced > 0.1, "weight is visual only, network unchanged");
    assert!((loaded.nearest_anchor(edge, 2.).unwrap() - edge).len() < 0.001);
    loaded.set_spider_load(None);
    for _ in 0..360 {
        loaded.tick(DT, FAR);
        unloaded.tick(DT, FAR);
    }
    let recovered = distance_sum(&loaded, &unloaded);
    assert!(
        recovered < displaced,
        "released load did not recover: {displaced}->{recovered}"
    );
    assert!((loaded.nearest_anchor(edge, 2.).unwrap() - edge).len() < 0.001);
}

#[test]
fn fixed_substeps_keep_dynamic_web_finite_and_comparable_across_tick_rates() {
    let mut fast = built();
    let mut slow = fast.clone();
    let hub = fast.hub();
    let point = fast.nearest_support(hub, 25.).unwrap();
    assert!(fast.pluck(point, V::new(95., -85.)));
    assert!(slow.pluck(point, V::new(95., -85.)));
    for _ in 0..240 {
        fast.tick(1. / 120., FAR);
    }
    for _ in 0..60 {
        slow.tick(1. / 30., FAR);
    }
    let center = slow.surface_center();
    let count = slow.segments().count();
    for w in [&fast, &slow] {
        assert!(!w.has_damage(), "gentle pluck caused permanent tear");
        assert_eq!(w.segments().count(), count);
        for (a, b, tension) in w.segments() {
            for p in [a, b] {
                assert!(p.x.is_finite() && p.y.is_finite());
                assert!((p.x - center.x).abs() < 192.01 && (p.y - center.y).abs() < 192.01);
            }
            assert!(tension.is_finite() && (0.0..=1.0).contains(&tension));
        }
    }
    assert!(distance_sum(&fast, &slow) / (count as f32) < 0.5);
}

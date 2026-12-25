//! Persistent strand network for the desktop spider. All public positions are desktop pixels.
//! Every physical strand has a free half-point, including silk between two fixed anchors.
//! Body movement drives construction; advancing wall-clock time cannot generate silk.
use super::{Bounds, Species, V};

const H: f32 = 1.0 / 120.0;
const LIMIT: f32 = 110.0;
const ARRIVAL: f32 = 8.0;
pub const WEB_HIT_RADIUS: f32 = 12.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy)]
struct Particle {
    home: V,
    p: V,
    old: V,
    pinned: bool,
    active: bool,
    mass: f32,
    force: f32,
}
#[derive(Debug, Clone, Copy)]
struct Strand {
    a: usize,
    m: usize,
    b: usize,
    rest: [f32; 2],
    stress: f32,
    lambda: [f32; 2],
    fatigue: f32,
    capture: bool,
    intact: bool,
}
#[derive(Debug, Clone, Copy)]
struct Visit {
    at: usize,
    lay: bool,
    capture: bool,
}
#[derive(Debug, Clone, Copy)]
struct Hit {
    strand: usize,
    a: usize,
    b: usize,
    t: f32,
}
#[derive(Debug, Clone, Copy)]
struct Grip {
    hit: Hit,
    offset: V,
    start: V,
    goal: V,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreyGrip {
    generation: u64,
    serial: u64,
}
#[derive(Debug, Clone, Copy)]
struct TrappedPrey {
    grip: PreyGrip,
    hit: Hit,
    secured: bool,
    age: f32,
}
#[derive(Debug, Clone)]
pub struct WebPhysics {
    center: V,
    generation: u64,
    pattern_seed: u64,
    surface: V,
    min: V,
    max: V,
    hub_id: Option<usize>,
    nodes: Vec<Particle>,
    strands: Vec<Strand>,
    route: Vec<Visit>,
    step: usize,
    last: Option<usize>,
    grip: Option<Grip>,
    body_load: Option<(V, f32)>,
    previous_cursor: Option<V>,
    clock: f32,
    wave: f32,
    disturbance: Option<(V, f32)>,
    prey_signal: Option<(V, f32)>,
    trapped_prey: Option<TrappedPrey>,
    prey_serial: u64,
    prey_cooldown: f32,
    probe_cooldown: f32,
}

// Small deterministic, dependency-free SplitMix64 generator. The generation counter is
// retained through resets, including same-corner rebuilds; no wall clock is needed.
struct PatternRng(u64);
impl PatternRng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        let u = (self.next() >> 40) as f32 / 16_777_216.0;
        lo + (hi - lo) * u
    }
    fn integer(&mut self, lo: usize, hi: usize) -> usize {
        lo + (self.next() % (hi - lo + 1) as u64) as usize
    }
}

fn finite(p: V) -> bool {
    p.x.is_finite() && p.y.is_finite()
}
fn dot(a: V, b: V) -> f32 {
    a.x * b.x + a.y * b.y
}

fn sweep_contact(from: V, delta: V, a: V, b: V, radius: f32) -> Option<(f32, f32)> {
    let len2 = dot(delta, delta);
    if len2 < 0.0001 {
        return None;
    }
    let ab = b - a;
    let ab2 = dot(ab, ab);
    let mut best = None;
    let mut consider = |u: f32| {
        if !(0.0..=1.0).contains(&u) {
            return;
        }
        let fly = from + delta * u;
        let t = (dot(fly - a, ab) / ab2.max(0.0001)).clamp(0., 1.);
        if (fly - a - ab * t).len() <= radius + 0.001 && best.is_none_or(|(old, _)| u < old) {
            best = Some((u, t));
        }
    };
    consider(0.);
    // Crossing the actual silk's narrow finite collision capsule: test the strip
    // boundaries and endpoint circles analytically, never skip a strand between frames.
    if ab2 > 0.0001 {
        let unit = ab / ab2.sqrt();
        let normal = V::new(-unit.y, unit.x);
        let sd = dot(from - a, normal);
        let dv = dot(delta, normal);
        if dv.abs() > 0.00001 {
            consider((radius - sd) / dv);
            consider((-radius - sd) / dv);
        }
    }
    for end in [a, b] {
        let m = from - end;
        let bq = dot(m, delta);
        let c = dot(m, m) - radius * radius;
        let discriminant = bq * bq - len2 * c;
        if discriminant >= 0. {
            consider((-bq - discriminant.sqrt()) / len2);
        }
    }
    best
}

impl WebPhysics {
    pub fn new(center: V, species: Species) -> Self {
        let mut w = Self {
            center,
            generation: 0,
            pattern_seed: 0,
            surface: center,
            min: center - V::new(LIMIT, LIMIT),
            max: center + V::new(LIMIT, LIMIT),
            hub_id: None,
            nodes: vec![],
            strands: vec![],
            route: vec![],
            step: 0,
            last: None,
            grip: None,
            body_load: None,
            previous_cursor: None,
            clock: 0.0,
            wave: 0.0,
            disturbance: None,
            prey_signal: None,
            trapped_prey: None,
            prey_serial: 0,
            prey_cooldown: 0.,
            probe_cooldown: 0.,
        };
        w.plan(species);
        w
    }
    #[cfg(test)]
    pub fn reset(&mut self, center: V, species: Species) {
        let generation = self.generation;
        let pattern_seed = self.pattern_seed;
        *self = Self::new(center, species);
        self.generation = generation;
        self.pattern_seed = pattern_seed;
    }

    /// Install an edge-supported corner web in work-area coordinates. The returned position
    /// is its hub; the overlay may be centered elsewhere to show all supporting silk.
    pub fn reset_corner(&mut self, bounds: Bounds, corner: Corner, species: Species) -> V {
        let generation = self.generation.wrapping_add(1);
        let pattern_seed = self.pattern_seed;
        let mut rng = PatternRng(generation.wrapping_mul(0x4a39b70d12a4f3a9) ^ pattern_seed);
        let flip_x = matches!(corner, Corner::TopRight | Corner::BottomRight);
        let flip_y = matches!(corner, Corner::BottomLeft | Corner::BottomRight);
        let w = (bounds.right - bounds.left).max(0.);
        let h = (bounds.bottom - bounds.top).max(0.);
        let extent_x = (w.min(368.) - 12.).max(0.);
        let extent_y = (h.min(368.) - 12.).max(0.);
        let p = |x: f32, y: f32| {
            let x = 6. + x * extent_x / 356.;
            let y = 6. + y * extent_y / 356.;
            bounds.clamp(
                V::new(
                    if flip_x {
                        bounds.right - x
                    } else {
                        bounds.left + x
                    },
                    if flip_y {
                        bounds.bottom - y
                    } else {
                        bounds.top + y
                    },
                ),
                4.,
            )
        };
        // Alternating non-overlapping x bands guarantee a distinct hub each normal-size rebuild.
        let hub_x = rng.range(96., 109.)
            + if generation.is_multiple_of(2) {
                17.
            } else {
                0.
            };
        let hub = p(hub_x, rng.range(94., 124.));
        if species != Species::DarwinBark {
            let safe = bounds.clamp(hub, 62.);
            *self = Self::new(safe, species);
            self.generation = generation;
            self.pattern_seed = pattern_seed;
            self.min = bounds.clamp(self.min, 4.);
            self.max = bounds.clamp(self.max, 4.);
            for n in &mut self.nodes {
                n.home = bounds.clamp(n.home, 4.);
                n.p = n.home;
                n.old = n.home;
            }
            return self.hub();
        }
        *self = Self::new(hub, Species::Jumping); // empty topology, then add corner silk
        self.generation = generation;
        self.pattern_seed = pattern_seed;
        self.surface = p(178., 178.);
        let a = p(0., 0.);
        let z = p(356., 356.);
        self.min = V::new(a.x.min(z.x), a.y.min(z.y));
        self.max = V::new(a.x.max(z.x), a.y.max(z.y));
        let h = self.node(hub, false);
        self.hub_id = Some(h);

        // A unique but convex triangular fan: two genuine edge supports hold the slanted
        // bridge, one near the corner holds its T. Ordered side subdivisions are bowed
        // slightly outward, so spokes from the hub cannot cross.
        let ay = rng.range(290., 345.);
        let bx = rng.range(290., 345.);
        let av = V::new(rng.range(21., 32.), ay - rng.range(25., 37.));
        let bv = V::new(bx - rng.range(25., 37.), rng.range(21., 32.));
        let cv = V::new(rng.range(18., 30.), rng.range(18., 30.));
        let bridge = rng.integer(4, 5);
        let top_side = rng.integer(2, 4);
        let left_side = rng.integer(2, 4);
        let spoke_count = bridge + top_side + left_side;
        let mut rims = Vec::with_capacity(spoke_count);
        for (u, v, n) in [(av, bv, bridge), (bv, cv, top_side), (cv, av, left_side)] {
            let d = v - u;
            let outward = V::new(-d.y, d.x).norm();
            let bulge = rng.range(4., 11.);
            for j in 0..n {
                let frac = if j == 0 {
                    0.
                } else {
                    (j as f32 + rng.range(-0.18, 0.18)) / n as f32
                };
                let q = u.lerp(v, frac) + outward * (4. * frac * (1. - frac) * bulge);
                rims.push(self.node(p(q.x, q.y), false));
            }
        }
        let a = self.node(p(3., ay), true);
        let z = self.node(p(bx, 3.), true);
        let base = self.node(p(rng.range(3., 5.), rng.range(3., 5.)), true);
        // Keep complexity bounded even for a large number of radials. Capture spacing
        // varies between turns and sectors, but radially ordered fractions never cross.
        let turns = rng.integer(4, (56 / spoke_count).clamp(4, 6));
        let mut gaps: Vec<f32> = (1..turns).map(|_| rng.range(0.85, 1.15)).collect();
        let start = rng.range(0.175, 0.205);
        let span = rng.range(0.60, 0.66);
        let total: f32 = gaps.iter().sum();
        for g in &mut gaps {
            *g *= span / total;
        }
        let drift = gaps.iter().copied().fold(f32::INFINITY, f32::min) * 0.36;
        let jitter: Vec<f32> = (0..spoke_count).map(|_| rng.range(-0.010, 0.010)).collect();
        let mut radius = start;
        let mut rings = Vec::with_capacity(turns);
        for r in 0..turns {
            if r > 0 {
                radius += gaps[r - 1];
            }
            let ring = (0..spoke_count)
                .map(|j| {
                    let frac = radius - drift * j as f32 / (spoke_count - 1) as f32 + jitter[j];
                    self.node(hub.lerp(self.nodes[rims[j]].home, frac), false)
                })
                .collect::<Vec<_>>();
            rings.push(ring);
        }
        let mid = bridge / 2;
        let t_side = bridge + top_side;
        self.visit(a, false);
        for &node in &rims[..=bridge] {
            self.visit(node, true);
        }
        self.visit(z, true);
        for &node in rims[mid..=bridge].iter().rev() {
            self.visit(node, false);
        }
        for ring in rings.iter().rev() {
            self.visit(ring[mid], true);
        }
        self.visit(h, true);
        for ring in &rings {
            self.visit(ring[t_side], true);
        }
        self.visit(rims[t_side], true);
        self.visit(base, true);
        self.visit(rims[t_side], false);
        for ring in rings.iter().rev() {
            self.visit(ring[t_side], false);
        }
        self.visit(h, false);
        for ring in &rings {
            self.visit(ring[mid], false);
        }
        self.visit(rims[mid], false);
        for &node in rims[..mid].iter().rev() {
            self.visit(node, false);
        }
        // Finish frame, then visit radials and the single continuous inward spiral.
        for &node in &rims[1..] {
            self.visit(node, true);
        }
        self.visit(rims[0], true);
        for j in 0..spoke_count {
            if j > 0 {
                self.visit(rims[j], false);
            }
            for ring in rings.iter().rev() {
                self.visit(ring[j], true);
            }
            self.visit(h, true);
            if j + 1 < spoke_count {
                for ring in &rings {
                    self.visit(ring[j], false);
                }
                self.visit(rims[j], false);
            }
        }
        for ring in &rings {
            self.visit(ring[0], false);
        }
        for (i, ring) in rings.iter().rev().enumerate() {
            if i != 0 {
                self.visit_capture(ring[0]);
            }
            for &n in &ring[1..] {
                self.visit_capture(n);
            }
        }
        self.hub()
    }
    /// Monotonic generation serial, retained through same-corner rebuild and repairs.
    pub fn seed_patterns(&mut self, seed: u64) {
        self.pattern_seed = seed;
    }
    /// Monotonic generation serial, retained through same-corner rebuild and repairs.
    pub fn pattern_id(&self) -> u32 {
        self.generation as u32
    }
    pub fn surface_center(&self) -> V {
        self.surface
    }
    pub fn hub(&self) -> V {
        self.hub_id.map_or(self.center, |i| self.nodes[i].p)
    }
    fn visit_capture(&mut self, at: usize) {
        self.visit(at, true);
        if let Some(last) = self.route.last_mut() {
            last.capture = true;
        }
    }
    fn node(&mut self, p: V, pinned: bool) -> usize {
        self.nodes.push(Particle {
            home: p,
            p,
            old: p,
            pinned,
            active: false,
            mass: 0.16,
            force: 0.,
        });
        self.nodes.len() - 1
    }
    fn visit(&mut self, at: usize, lay: bool) {
        // Re-tracing an existing route doesn't lay (or draw) a second strand.
        let already = self.route.last().is_some_and(|last| {
            self.route.windows(2).any(|ab| {
                ab[1].lay
                    && ((ab[0].at == last.at && ab[1].at == at)
                        || (ab[1].at == last.at && ab[0].at == at))
            })
        });
        self.route.push(Visit {
            at,
            lay: lay && !already,
            capture: false,
        });
    }
    fn plan(&mut self, species: Species) {
        if species == Species::Jumping {
            return;
        } // dragline for jumping is separate, not a capture web.
        if species == Species::Wolf {
            // A few ground-level trip lines outside the retreat, not an orb.
            let coords = [
                (-58., 23., true),
                (-12., 12., false),
                (38., -13., true),
                (53., 22., true),
                (-35., 43., true),
            ];
            let ids = coords.map(|(x, y, pin)| self.node(self.center + V::new(x, y), pin));
            for (i, lay) in [
                (0, false),
                (1, true),
                (2, true),
                (1, false),
                (3, true),
                (1, false),
                (4, true),
            ] {
                self.visit(ids[i], lay);
            }
            return;
        }
        // Darwin's bark spider: bridge first, vertical T to a lower attachment second,
        // with the orb supported BELOW the bridge by only three external anchors.
        // No secondary frame. All internal web junctions are dynamic.
        let outer = [
            (-5., -63.),
            (70., -66.),
            (86., -5.),
            (58., 48.),
            (12., 74.),
            (-41., 60.),
            (-78., 19.),
            (-70., -68.),
        ];
        let rims = outer.map(|(x, y)| self.node(self.center + V::new(x, y), false));
        let l = self.node(self.center + V::new(-103., -79.), true);
        let r = self.node(self.center + V::new(104., -76.), true);
        let base = self.node(self.center + V::new(16., 99.), true);
        let hub = self.node(self.center + V::new(-3., -7.), false);
        self.hub_id = Some(hub);
        let rings = std::array::from_fn::<_, 3, _>(|r| {
            std::array::from_fn::<_, 8, _>(|j| {
                // The slight radial drift along each revolution makes the capture silk one spiral.
                let near = self.nodes[hub].home;
                let t = 0.21 + 0.24 * r as f32 - 0.12 * j as f32 / 7.0;
                self.node(near.lerp(self.nodes[rims[j]].home, t), false)
            })
        });
        self.visit(l, false);
        for at in [rims[7], rims[0], rims[1], r] {
            self.visit(at, true);
        } // pay out bridge
        for at in [rims[1], rims[0]] {
            self.visit(at, false);
        }
        for ring in rings.iter().rev() {
            self.visit(ring[0], true);
        }
        self.visit(hub, true);
        for ring in &rings {
            self.visit(ring[4], true);
        }
        self.visit(rims[4], true);
        self.visit(base, true);
        self.visit(rims[4], false);
        for ring in rings.iter().rev() {
            self.visit(ring[4], false);
        }
        self.visit(hub, false);
        for ring in &rings {
            self.visit(ring[0], false);
        }
        self.visit(rims[0], false);
        for k in 1..=8 {
            self.visit(rims[k % 8], true);
        }
        for j in 0..8 {
            if j > 0 {
                self.visit(rims[j], false);
            } // walk one frame edge
            for ring in rings.iter().rev() {
                self.visit(ring[j], true);
            }
            self.visit(hub, true);
            // Return up the very same radial, without doubling the silk.
            if j != 7 {
                for ring in &rings {
                    self.visit(ring[j], false);
                }
                self.visit(rims[j], false);
            }
        }
        // Reach the starting place via spoke #0, then lay one continuous capture spiral inward.
        for ring in &rings {
            self.visit(ring[0], false);
        }
        for (i, ring) in rings.iter().rev().enumerate() {
            if i != 0 {
                self.visit_capture(ring[0]);
            }
            for &point in &ring[1..] {
                self.visit_capture(point);
            }
        }
    }
    pub fn next_target(&self) -> Option<V> {
        self.route.get(self.step).map(|v| self.nodes[v.at].p)
    }
    pub fn last_attachment(&self) -> Option<V> {
        if !self.route.get(self.step).is_some_and(|v| v.lay) {
            return None;
        }
        self.last.map(|i| self.nodes[i].p)
    }
    pub fn advance_at(&mut self, pos: V) -> bool {
        let Some(v) = self.route.get(self.step).copied() else {
            return false;
        };
        if !finite(pos) || (self.nodes[v.at].p - pos).len() > ARRIVAL {
            return false;
        }
        self.nodes[v.at].active = true;
        if v.lay {
            if let Some(a) = self.last {
                self.connect(a, v.at, v.capture);
            }
        }
        self.last = Some(v.at);
        self.step += 1;
        true
    }
    fn connect(&mut self, a: usize, b: usize, capture: bool) {
        if a == b {
            return;
        }
        let pa = self.nodes[a].p;
        // The spinner meters silk at each knot, maintaining planned prestress rather than
        // retaining excess slack from temporarily loaded or moving junctions.
        let payout = (self.nodes[a].home - self.nodes[b].home).len();
        let pb = self.nodes[b].p;
        if let Some(s) = self
            .strands
            .iter_mut()
            .find(|s| (s.a == a && s.b == b) || (s.a == b && s.b == a))
        {
            if !s.intact {
                s.intact = true;
                s.stress = 0.;
                s.fatigue = 0.;
                s.lambda = [0.; 2];
                let p = pa.lerp(pb, 0.5);
                let m = &mut self.nodes[s.m];
                m.p = p;
                m.old = p;
                m.active = true;
                s.rest = [(payout * 0.5 * if s.capture { 0.94 } else { 0.985 }).max(0.5); 2];
            }
            return;
        }
        let middle = self.node(pa.lerp(pb, 0.5), false);
        self.nodes[middle].active = true;
        let half = (payout * 0.5 * if capture { 0.94 } else { 0.985 }).max(0.5);
        self.strands.push(Strand {
            a,
            m: middle,
            b,
            rest: [half; 2],
            stress: 0.,
            lambda: [0.; 2],
            fatigue: 0.,
            capture,
            intact: true,
        });
    }
    pub fn progress(&self) -> f32 {
        if self.route.is_empty() {
            0.
        } else {
            self.step as f32 / self.route.len() as f32
        }
    }
    pub fn complete(&self) -> bool {
        !self.route.is_empty() && self.step >= self.route.len() && !self.has_damage()
    }
    pub fn has_damage(&self) -> bool {
        self.strands.iter().any(|s| !s.intact)
    }
    pub fn begin_repair(&mut self) {
        if self.step != self.route.len() {
            return;
        }
        for s in self.strands.iter().filter(|s| !s.intact) {
            self.route.extend([
                Visit {
                    at: s.a,
                    lay: false,
                    capture: false,
                },
                Visit {
                    at: s.b,
                    lay: true,
                    capture: s.capture,
                },
            ]);
        }
    }
    /// Two deformable halves per attached, unbroken strand. Tension is normalized to [0,1].
    #[cfg(test)]
    pub fn segments(&self) -> impl Iterator<Item = (V, V, f32)> + '_ {
        self.web_lines().map(|(a, b, t, _)| (a, b, t))
    }
    /// True last field denotes the thinner adhesive capture spiral.
    pub fn web_lines(&self) -> impl Iterator<Item = (V, V, f32, bool)> + '_ {
        self.strands.iter().filter(|s| s.intact).flat_map(|s| {
            let p = self.nodes[s.m].p;
            [
                (self.nodes[s.a].p, p, s.stress, s.capture),
                (p, self.nodes[s.b].p, s.stress, s.capture),
            ]
        })
    }
    /// Nearest point on actual unbroken silk, not on an invisible design guide.
    pub fn nearest_support(&self, point: V, radius: f32) -> Option<V> {
        self.contact(point, radius)
            .map(|(a, b, t)| self.nodes[a].p.lerp(self.nodes[b].p, t))
    }
    /// A physical external attachment, suitable for a fixed dragline anchor.
    pub fn nearest_anchor(&self, point: V, radius: f32) -> Option<V> {
        self.nodes
            .iter()
            .filter(|n| n.active && n.pinned)
            .map(|n| n.p)
            .filter(|p| (*p - point).len() <= radius)
            .min_by(|a, b| (*a - point).len().total_cmp(&(*b - point).len()))
    }
    pub fn set_spider_load(&mut self, contact: Option<(V, f32)>) {
        self.body_load = contact
            .filter(|(p, w)| finite(*p) && w.is_finite() && *w > 0.)
            .map(|(p, w)| (p, w.clamp(0., 1.5)));
    }

    fn pick(&self, point: V, radius: f32) -> Option<Hit> {
        self.pick_material(point, radius, None)
    }
    fn pick_material(&self, point: V, radius: f32, material: Option<bool>) -> Option<Hit> {
        if !finite(point) || !radius.is_finite() || radius <= 0. {
            return None;
        }
        let mut best = None;
        let mut distance = radius;
        for (strand, s) in self
            .strands
            .iter()
            .enumerate()
            .filter(|(_, s)| s.intact && material.is_none_or(|capture| s.capture == capture))
        {
            for (a, b) in [(s.a, s.m), (s.m, s.b)] {
                let start = self.nodes[a].p;
                let d = self.nodes[b].p - start;
                let t = (dot(point - start, d) / dot(d, d).max(0.0001)).clamp(0., 1.);
                let q = start + d * t;
                let error = (q - point).len();
                if error < distance {
                    distance = error;
                    best = Some(Hit { strand, a, b, t });
                }
            }
        }
        best
    }
    fn contact(&self, point: V, radius: f32) -> Option<(usize, usize, f32)> {
        self.pick(point, radius).map(|h| (h.a, h.b, h.t))
    }
    /// Hit-test the same physical geometry that the interaction surface renders.
    pub fn can_touch(&self, point: V) -> bool {
        self.pick(point, WEB_HIT_RADIUS).is_some()
    }
    /// Location and energy of recent actual virtual contact, for the spider's sensing.
    pub fn disturbance(&self) -> Option<(V, f32)> {
        self.disturbance.filter(|(_, power)| *power > 0.04)
    }
    fn contact_point(&self, h: Hit) -> V {
        self.nodes[h.a].p.lerp(self.nodes[h.b].p, h.t)
    }
    fn signal_contact(&mut self, point: V, energy: f32) {
        let energy = energy.clamp(0., 1.);
        let energy = if let Some((previous, power)) = self.disturbance {
            if (point - previous).len() < 18. {
                energy.max(power)
            } else {
                energy
            }
        } else {
            energy
        };
        self.disturbance = Some((point, energy));
        self.wave = self.wave.max(energy);
    }
    fn apply_velocity(&mut self, h: Hit, velocity: V) -> f32 {
        let velocity = velocity * (180. / velocity.len().max(180.));
        // A contact transfers momentum to its neighbouring nodes, not a remote midpoint.
        let wa = if self.nodes[h.a].pinned { 0. } else { 1. - h.t };
        let wb = if self.nodes[h.b].pinned { 0. } else { h.t };
        let sum = wa + wb;
        if sum > 0.001 {
            self.nodes[h.a].old = self.nodes[h.a].old - velocity * (H * wa / sum);
            self.nodes[h.b].old = self.nodes[h.b].old - velocity * (H * wb / sum);
        } else {
            let m = self.strands[h.strand].m;
            self.nodes[m].old = self.nodes[m].old - velocity * (H * 0.18);
        }
        velocity.len() / 180.
    }
    fn impulse_at(&mut self, h: Hit, velocity: V) {
        let energy = self.apply_velocity(h, velocity);
        self.signal_contact(self.contact_point(h), energy);
    }

    /// Probe a structural radius as an orb-weaver does with its front legs.
    /// Its own mechanical signal is NOT treated as an external mouse event.
    pub fn self_probe(&mut self, point: V) -> bool {
        let Some(h) = self.pick_material(point, 12., Some(false)) else {
            return false;
        };
        if self.probe_cooldown > 0. {
            return true;
        }
        let axis = (self.nodes[h.b].p - self.nodes[h.a].p).norm();
        let normal = V::new(-axis.y, axis.x);
        // Small radial pull plus transverse vibration, never enough to direct-tear silk.
        let velocity = axis * 20. + normal * 26.;
        let energy = self.apply_velocity(h, velocity);
        self.wave = self.wave.max(energy);
        self.probe_cooldown = 0.26;
        true
    }
    /// A virtual insect only catches on intact adhesive capture silk.
    pub fn nearest_capture(&self, point: V, radius: f32) -> Option<V> {
        self.pick_material(point, radius, Some(true))
            .map(|h| self.contact_point(h))
    }

    /// An opaque contact follows the original silk segment, not whichever thread is
    /// spatially nearest after deformation. This prevents a captured fly teleporting.
    pub fn prey_position(&self, grip: PreyGrip) -> Option<V> {
        self.valid_prey(grip).map(|p| self.contact_point(p.hit))
    }
    fn valid_prey(&self, grip: PreyGrip) -> Option<TrappedPrey> {
        self.trapped_prey.filter(|p| {
            p.grip == grip
                && p.grip.generation == self.generation
                && self
                    .strands
                    .get(p.hit.strand)
                    .is_some_and(|s| s.intact && s.capture)
        })
    }
    /// The first swept collision with intact adhesive silk retains the virtual prey.
    /// A deliberately dropped insect (zero motion) uses a small six-pixel contact radius.
    pub fn prey_impact(&mut self, from: V, to: V) -> Option<PreyGrip> {
        if !finite(from) || !finite(to) || self.trapped_prey.is_some() {
            return None;
        }
        let delta = to - from;
        let hit = if delta.len() < 0.01 {
            self.pick_material(to, 6., Some(true))?
        } else {
            let mut best = None;
            let mut time = 2.;
            for (strand, s) in self
                .strands
                .iter()
                .enumerate()
                .filter(|(_, s)| s.intact && s.capture)
            {
                for (a, b) in [(s.a, s.m), (s.m, s.b)] {
                    if let Some((u, t)) =
                        sweep_contact(from, delta, self.nodes[a].p, self.nodes[b].p, 3.5)
                    {
                        if u < time {
                            time = u;
                            best = Some(Hit { strand, a, b, t });
                        }
                    }
                }
            }
            best?
        };
        self.prey_serial = self.prey_serial.wrapping_add(1);
        let grip = PreyGrip {
            generation: self.generation,
            serial: self.prey_serial,
        };
        let velocity = if delta.len() < 0.01 {
            V::new(0., 38.)
        } else {
            delta.norm() * (delta.len() * 24.).clamp(45., 135.)
        };
        let energy = self.apply_velocity(hit, velocity);
        self.wave = self.wave.max(energy);
        self.prey_signal = Some((self.contact_point(hit), energy));
        self.trapped_prey = Some(TrappedPrey {
            grip,
            hit,
            secured: false,
            age: 0.,
        });
        self.prey_cooldown = 0.18;
        Some(grip)
    }
    pub fn struggle_gripped(&mut self, grip: PreyGrip, phase: f32, strength: f32) -> bool {
        let Some(p) = self.valid_prey(grip) else {
            return false;
        };
        if p.secured {
            return false;
        }
        self.prey_pulse(p.hit, phase, strength)
    }
    /// Contact, not mere elapsed flight time or pointer location, secures the prey.
    pub fn secure_prey(&mut self, grip: PreyGrip, contact: V) -> bool {
        let Some(mut p) = self.valid_prey(grip) else {
            return false;
        };
        if !finite(contact) || (self.contact_point(p.hit) - contact).len() > 18. {
            return false;
        }
        p.secured = true;
        self.trapped_prey = Some(p);
        self.prey_signal = None;
        true
    }
    pub fn release_prey(&mut self, grip: PreyGrip) {
        if self.trapped_prey.is_some_and(|p| p.grip == grip) {
            self.trapped_prey = None;
            self.prey_signal = None;
        }
    }

    /// Periodic virtual-prey movement on real sticky silk. Phase is a caller-supplied
    /// animation angle in radians; strength 0..1. A time gate prevents frame-rate-dependent
    /// force accumulation. This signal is separate from mouse and self-probe events.
    #[cfg(test)]
    pub fn prey_struggle(&mut self, point: V, phase: f32, strength: f32) -> bool {
        if !phase.is_finite() || !strength.is_finite() || strength <= 0. {
            return false;
        }
        let Some(h) = self.pick_material(point, 10., Some(true)) else {
            return false;
        };
        self.prey_pulse(h, phase, strength)
    }
    fn prey_pulse(&mut self, h: Hit, phase: f32, strength: f32) -> bool {
        if !phase.is_finite() || !strength.is_finite() || strength <= 0. {
            return false;
        }
        if self.prey_cooldown > 0. {
            return true;
        }
        let axis = (self.nodes[h.b].p - self.nodes[h.a].p).norm();
        let normal = V::new(-axis.y, axis.x);
        let beat = phase.sin();
        let velocity = (axis * (phase.cos() * 18.)
            + normal * (if beat >= 0. { 1. } else { -1. } * (30. + 35. * beat.abs())))
            * strength.clamp(0., 1.);
        let energy = self.apply_velocity(h, velocity);
        self.wave = self.wave.max(energy);
        self.prey_signal = Some((self.contact_point(h), energy));
        self.prey_cooldown = 0.18;
        true
    }
    pub fn prey_signal(&self) -> Option<(V, f32)> {
        self.prey_signal.filter(|(_, energy)| *energy > 0.04)
    }

    /// Tap actual silk in its transverse direction. A click is a real wave even without drag.
    pub fn touch_at(&mut self, cursor: V) -> bool {
        let Some(h) = self.pick(cursor, WEB_HIT_RADIUS) else {
            return false;
        };
        let axis = (self.nodes[h.b].p - self.nodes[h.a].p).norm();
        let mut normal = V::new(-axis.y, axis.x);
        if dot(normal, cursor - self.contact_point(h)) < 0. {
            normal = normal * -1.;
        }
        self.impulse_at(h, normal * 100.);
        true
    }
    fn tear(&mut self, i: usize) {
        let s = self.strands[i];
        if !s.intact {
            return;
        }
        self.strands[i].intact = false;
        if self.trapped_prey.is_some_and(|p| p.hit.strand == i) {
            self.trapped_prey = None;
            self.prey_signal = None;
        }
        self.nodes[s.m].active = false;
        // Released tensile energy recoils from the fracture through the attached graph.
        let middle = self.nodes[s.m].p;
        for end in [s.a, s.b] {
            let n = &mut self.nodes[end];
            if !n.pinned {
                let recoil = (n.p - middle).norm() * (25. + 55. * s.stress);
                n.old = n.old - recoil * H;
            }
        }
        if self.grip.is_some_and(|g| g.hit.strand == i) {
            self.grip = None;
        }
        self.signal_contact(middle, 1.);
    }

    fn bounded(&self, p: V) -> V {
        V::new(
            p.x.clamp(self.min.x, self.max.x),
            p.y.clamp(self.min.y, self.max.y),
        )
    }

    pub fn grab(&mut self, cursor: V) -> bool {
        let Some(mut hit) = self.pick(cursor, WEB_HIT_RADIUS) else {
            return false;
        };
        // Fingers close around a point just off an immovable support, not the support itself.
        if self.nodes[hit.a].pinned {
            hit.t = hit.t.max(0.12);
        }
        if self.nodes[hit.b].pinned {
            hit.t = hit.t.min(0.88);
        }
        let point = self.contact_point(hit);
        self.touch_at(cursor);
        self.grip = Some(Grip {
            hit,
            offset: point - cursor,
            start: cursor,
            goal: point,
        });
        true
    }
    pub fn drag(&mut self, cursor: V) {
        let Some(mut g) = self.grip else {
            return;
        };
        if !finite(cursor) {
            return;
        }
        let strand = g.hit.strand;
        let s = self.strands[strand];
        let a = self.nodes[s.a].p;
        let b = self.nodes[s.b].p;
        let intended = cursor + g.offset;
        let goal = self.bounded(intended);
        let pull =
            ((intended - a).len() + (intended - b).len()) / s.rest.iter().sum::<f32>().max(1.);
        if (cursor - g.start).len() > 30. && pull > if s.capture { 2.05 } else { 1.55 } {
            self.tear(strand);
            return;
        }
        let energy = ((goal - g.goal).len() * 0.045).min(0.8);
        if energy > 0.015 {
            self.signal_contact(self.contact_point(g.hit), energy);
        }
        g.goal = goal;
        self.grip = Some(g);
    }
    pub fn release(&mut self) {
        if let Some(g) = self.grip.take() {
            // The elastic network already stores strain. Leave positions and velocities intact
            // so removal of the contact constraint releases that stored potential energy.
            let s = self.strands[g.hit.strand];
            if s.intact {
                let point = self.contact_point(g.hit);
                self.signal_contact(point, (s.stress * 1.5).max(0.12));
            }
        }
    }
    #[cfg(test)]
    pub fn vibration(&self) -> f32 {
        self.wave
    }
    /// Local physical pluck, velocity in desktop px/s.
    #[cfg(test)]
    pub fn pluck(&mut self, cursor: V, impulse: V) -> bool {
        if !finite(impulse) {
            return false;
        }
        let Some(h) = self.pick(cursor, 13.) else {
            return false;
        };
        self.impulse_at(h, impulse);
        true
    }
    pub fn tick(&mut self, dt: f32, cursor: V) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        let dt = dt.min(0.12);
        if finite(cursor) {
            if let Some(old) = self.previous_cursor {
                let delta = cursor - old;
                // Passive interaction is deliberately light and only from a moving pointer.
                if self.grip.is_none() && delta.len() > 0.15 && delta.len() < 120. {
                    let velocity = delta / dt;
                    // Sample the actual pointer path so rapid crossings between frames
                    // still touch the strand. Ignore long jumps/teleports entirely.
                    let samples = (delta.len() / 10.).ceil().clamp(1., 12.) as usize;
                    for i in (1..=samples).rev() {
                        let p = old.lerp(cursor, i as f32 / samples as f32);
                        if let Some(hit) = self.pick(p, 8.) {
                            self.impulse_at(hit, velocity * (23. / velocity.len().max(23.)));
                            break;
                        }
                    }
                }
            }
            self.previous_cursor = Some(cursor);
        }
        self.clock = (self.clock + dt).min(H * 16.);
        while self.clock >= H {
            self.substep();
            self.clock -= H;
        }
    }

    fn substep(&mut self) {
        // Mass-scaled unilateral eXtended Position Based Dynamics. Each strand has two
        // subsegments sharing a deformable midpoint; shared junctions transmit load.
        // Material values are artistic desktop-scale approximations, not laboratory units.
        let grip = self.grip;
        self.prey_cooldown = (self.prey_cooldown - H).max(0.);
        if let Some(mut prey) = self.trapped_prey {
            prey.age += H;
            // Untended insects can pull free after a finite retention interval.
            self.trapped_prey = if prey.secured || prey.age < 32. {
                Some(prey)
            } else {
                None
            };
        }
        self.probe_cooldown = (self.probe_cooldown - H).max(0.);
        if let Some((p, v)) = self.prey_signal {
            self.prey_signal = Some((p, v * 0.985));
        }
        if let Some((point, power)) = self.disturbance {
            self.disturbance = Some((point, power * 0.983));
        }
        let fixed_count = self.nodes.iter().filter(|n| n.active && n.pinned).count();
        // While the first bridge is being laid the spinner holds the loose end in
        // tension until the external three-point support is secured.
        let leading = if fixed_count < 3 && self.step < self.route.len() {
            self.last
        } else {
            None
        };
        for p in &mut self.nodes {
            p.mass = 0.16;
            p.force = 0.;
        }
        for s in self.strands.iter_mut().filter(|s| s.intact) {
            let mass = (s.rest[0] + s.rest[1]) * if s.capture { 0.004 } else { 0.009 };
            self.nodes[s.a].mass += mass * 0.25;
            self.nodes[s.b].mass += mass * 0.25;
            self.nodes[s.m].mass += mass * 0.50;
            s.lambda = [0.; 2];
        }
        if let Some((point, weight)) = self.body_load {
            if let Some((a, b, t)) = self.contact(point, 15.) {
                // The spinner keeps a safety line and braces several legs while tying the scaffold.
                // Its completed web carries the full suspended body weight.
                let braced = if self.step < self.route.len() {
                    0.37
                } else {
                    1.
                };
                let force = weight * 320. * braced;
                self.nodes[a].force += force * (1. - t);
                self.nodes[b].force += force * t;
            }
        }
        // A captured virtual insect adds a small weight at its genuine silk contact.
        if let Some(prey) = self.trapped_prey {
            let h = prey.hit;
            self.nodes[h.a].force += 19. * (1. - h.t);
            self.nodes[h.b].force += 19. * h.t;
        }
        for (i, p) in self.nodes.iter_mut().enumerate() {
            if !p.active || p.pinned || Some(i) == leading {
                p.old = p.p;
                continue;
            }

            // Air drag removes kinetic energy. Slack silk transmits no compression.
            let velocity = (p.p - p.old) * 0.989;
            let acceleration = V::new(0., 18. + p.force / p.mass.max(0.12));
            p.old = p.p;
            p.p = p.p + velocity + acceleration * (H * H);
        }
        for _ in 0..10 {
            if let Some(g) = grip {
                let h = g.hit;
                if self.strands[h.strand].intact {
                    let wa = if self.nodes[h.a].pinned || Some(h.a) == leading {
                        0.
                    } else {
                        1. / self.nodes[h.a].mass
                    };
                    let wb = if self.nodes[h.b].pinned || Some(h.b) == leading {
                        0.
                    } else {
                        1. / self.nodes[h.b].mass
                    };
                    let u = 1. - h.t;
                    let t = h.t;
                    let denom = wa * u * u + wb * t * t + 0.12;
                    let error = (g.goal - self.contact_point(h)) * 0.65;
                    let correction = error * (1. / denom);
                    self.nodes[h.a].p = self.nodes[h.a].p + correction * (wa * u);
                    self.nodes[h.b].p = self.nodes[h.b].p + correction * (wb * t);
                }
            }
            for s in self.strands.iter_mut().filter(|s| s.intact) {
                for (index, (a, b)) in [(s.a, s.m), (s.m, s.b)].into_iter().enumerate() {
                    let rest = s.rest[index];
                    let d = self.nodes[b].p - self.nodes[a].p;
                    let length = d.len();
                    if length < 0.0001 {
                        continue;
                    }
                    let wa = if self.nodes[a].pinned || Some(a) == leading {
                        0.
                    } else {
                        1. / self.nodes[a].mass
                    };
                    let wb = if self.nodes[b].pinned || Some(b) == leading {
                        0.
                    } else {
                        1. / self.nodes[b].mass
                    };
                    if wa + wb <= 0. {
                        continue;
                    }
                    // Compliance proportional to rest length reproduces elastic stretch;
                    // adhesive capture silk is intentionally much softer than dragline silk.
                    let alpha = rest * if s.capture { 0.30 } else { 0.028 };
                    let old = s.lambda[index];
                    let next = (old + (length - rest - alpha * old) / (wa + wb + alpha)).max(0.);
                    s.lambda[index] = next;
                    let corr = d * ((next - old) / length);
                    self.nodes[a].p = self.nodes[a].p + corr * wa;
                    self.nodes[b].p = self.nodes[b].p - corr * wb;
                }
            }
        }
        let (min, max) = (self.min, self.max);
        let mut velocity_peak = 0.0_f32;
        let hub = self.hub();
        for p in &mut self.nodes {
            if !p.active || p.pinned {
                continue;
            }
            let bounded = V::new(p.p.x.clamp(min.x, max.x), p.p.y.clamp(min.y, max.y));
            let clipped = bounded - p.p;
            p.p = bounded;
            if clipped.len() > 0.001 {
                p.old = p.old + clipped;
            }
            // Genuine particle motion propagates along the network before it is sensed.
            let speed = (p.p - p.old).len() / H;
            let gain = 0.15 + 0.85 * (1. - (p.p - hub).len() / 180.).max(0.);
            velocity_peak = velocity_peak.max((speed / 190.).min(1.) * gain);
        }
        self.wave = (self.wave * 0.977).max(velocity_peak);
        let mut fracture = None;
        let mut max_fatigue = 1.;
        for (i, s) in self
            .strands
            .iter_mut()
            .enumerate()
            .filter(|(_, s)| s.intact)
        {
            let e0 = ((self.nodes[s.a].p - self.nodes[s.m].p).len() / s.rest[0] - 1.).max(0.);
            let e1 = ((self.nodes[s.b].p - self.nodes[s.m].p).len() / s.rest[1] - 1.).max(0.);
            let strain = e0.max(e1);
            let limit = if s.capture { 1.05 } else { 0.55 };
            let tension = if s.capture {
                strain * 1.15
            } else {
                strain * 2.5
            };
            s.stress = (s.stress * 0.94).max(tension.min(1.));
            // A transient tug can relax, while sustained over-extension accumulates
            // fatigue. Break only the most strained link per substep, never the whole web.
            let overload = (strain / limit - 1.).max(0.);
            s.fatigue =
                (s.fatigue + H * (overload * 3. - if overload == 0. { 1.1 } else { 0. })).max(0.);
            if s.fatigue > max_fatigue && (grip.is_some() || self.step >= self.route.len()) {
                max_fatigue = s.fatigue;
                fracture = Some(i);
            }
        }
        if let Some(i) = fracture {
            self.tear(i);
        }
        // A held, stretched strand is a sustained tactile loading signal, not only a
        // transient mouse-motion event. Unstrained stationary touch decays as usual.
        if let Some(g) = self.grip {
            let s = self.strands[g.hit.strand];
            let energy = ((s.stress - 0.075) * 1.6).clamp(0., 0.65);
            if s.intact && energy > 0.09 {
                self.signal_contact(self.contact_point(g.hit), energy);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn built(s: Species) -> WebPhysics {
        let mut w = WebPhysics::new(V::new(10., 20.), s);
        while let Some(target) = w.next_target() {
            assert!(w.advance_at(target));
        }
        w
    }
    #[test]
    fn attachments_need_the_spinner_and_a_continuous_route() {
        let mut w = WebPhysics::new(V::default(), Species::DarwinBark);
        for _ in 0..180 {
            w.tick(1. / 60., V::new(-900., -900.));
        }
        assert_eq!(w.segments().count(), 0);
        assert!(!w.advance_at(V::new(900., 900.)));
        let mut prev = None;
        while let Some(target) = w.next_target() {
            let v = w.route[w.step];
            if let Some(p) = prev {
                if !v.lay {
                    assert!(
                        w.strands
                            .iter()
                            .any(|s| (s.a == p && s.b == v.at) || (s.b == p && s.a == v.at)),
                        "construction transit must follow existing silk"
                    );
                }
            }
            assert!(w.advance_at(target));
            prev = Some(v.at);
        }
        assert!(w.complete());
        assert!(w.segments().count() > 100);
    }
    #[test]
    fn strand_midpoint_can_be_plucked_and_anchors_remain_fixed() {
        let mut w = built(Species::DarwinBark);
        let s = w.strands[0];
        let m = w.nodes[s.m].p;
        assert!(w.pluck(m, V::new(0., 130.)));
        w.tick(H, V::default());
        assert!(w.vibration() > 0.);
        assert!((w.nodes[s.m].p - m).len() > 0.1);
        assert!((w.nodes[s.a].home - w.nodes[s.a].p).len() < 0.0001);
        assert_eq!(w.nodes.iter().filter(|p| p.pinned).count(), 3);
        assert!(w
            .nodes
            .iter()
            .filter(|p| p.pinned)
            .all(|p| (p.p - p.home).len() < 0.0001));
        for _ in 0..200 {
            w.tick(0.1, V::default());
        }
        assert!(w
            .segments()
            .all(|(a, b, t)| finite(a) && finite(b) && (0.0..=1.).contains(&t)));
    }
    #[test]
    fn severe_drag_tears_one_strand_and_spider_must_repair_in_person() {
        let mut w = built(Species::DarwinBark);
        let n = w.segments().count();
        let m = w.nodes[w.strands[0].m].p;
        assert!(w.grab(m));
        w.drag(m + V::new(0., 16.));
        w.tick(H, V::default());
        assert!(w.segments().any(|(_, _, t)| t > 0.01));
        w.drag(m + V::new(0., 300.));
        w.release();
        assert!(w.has_damage());
        assert_eq!(w.segments().count(), n - 2);
        w.begin_repair();
        assert!(!w.complete());
        while let Some(target) = w.next_target() {
            assert!(w.advance_at(target));
        }
        assert!(w.complete());
        assert_eq!(w.segments().count(), n);
    }
    #[test]
    fn ground_spider_and_jumper_do_not_spin_an_orb() {
        let mut w = built(Species::Wolf);
        assert_eq!(w.segments().count(), 8);
        w.reset(V::default(), Species::Jumping);
        assert!(w.next_target().is_none());
        assert_eq!(w.segments().count(), 0);
    }

    #[test]
    fn all_four_corner_webs_attach_to_real_edges_and_fit_the_surface() {
        for bounds in [
            Bounds {
                left: -1536.,
                top: -864.,
                right: 0.,
                bottom: 0.,
            },
            Bounds {
                left: 8.,
                top: 6.,
                right: 260.,
                bottom: 180.,
            },
        ] {
            for corner in [
                Corner::TopLeft,
                Corner::TopRight,
                Corner::BottomLeft,
                Corner::BottomRight,
            ] {
                let mut w = WebPhysics::new(V::default(), Species::Jumping);
                let hub = w.reset_corner(bounds, corner, Species::DarwinBark);
                let c = w.surface_center();
                assert!((hub - c).len() > 10.);
                let mut prior = None;
                while let Some(t) = w.next_target() {
                    let v = w.route[w.step];
                    if let Some(p) = prior {
                        if !v.lay {
                            assert!(w
                                .strands
                                .iter()
                                .any(|s| (s.a == p && s.b == v.at) || (s.b == p && s.a == v.at)));
                        }
                    }
                    assert!(w.advance_at(t));
                    prior = Some(v.at);
                }
                assert!(w.complete());
                let anchors: Vec<_> = w
                    .nodes
                    .iter()
                    .filter(|n| n.pinned)
                    .map(|n| n.home)
                    .collect();
                assert_eq!(anchors.len(), 3);
                let horizontal = if matches!(corner, Corner::TopRight | Corner::BottomRight) {
                    bounds.right
                } else {
                    bounds.left
                };
                let vertical = if matches!(corner, Corner::BottomLeft | Corner::BottomRight) {
                    bounds.bottom
                } else {
                    bounds.top
                };
                assert!(anchors
                    .iter()
                    .all(|p| (p.x - horizontal).abs() <= 12. || (p.y - vertical).abs() <= 12.));
                assert!(
                    anchors
                        .iter()
                        .filter(|p| (p.x - horizontal).abs() <= 12.)
                        .count()
                        >= 2
                );
                assert!(
                    anchors
                        .iter()
                        .filter(|p| (p.y - vertical).abs() <= 12.)
                        .count()
                        >= 2
                );
                assert!(w.web_lines().filter(|v| v.3).count() >= 62);
                let first = w.strands[0];
                let m = w.nodes[first.m].p;
                assert!(w.grab(m));
                w.drag(m + V::new(0., 450.));
                w.release();
                assert!(w.has_damage());
                w.begin_repair();
                while let Some(t) = w.next_target() {
                    assert!(w.advance_at(t));
                }
                assert!(w.complete());
                for _ in 0..120 {
                    w.tick(0.016, V::new(-5000., -5000.));
                }
                assert!(w.web_lines().all(|(a, b, t, _)| {
                    (0.0..=1.0).contains(&t)
                        && [a, b].iter().all(|v| {
                            finite(*v)
                                && (v.x - c.x).abs() <= 184.
                                && (v.y - c.y).abs() <= 184.
                                && v.x >= bounds.left
                                && v.x <= bounds.right
                                && v.y >= bounds.top
                                && v.y <= bounds.bottom
                        })
                }));
            }
        }
    }

    #[test]
    fn consecutive_same_corner_patterns_vary_but_reproduce_and_stay_connected() {
        let b = Bounds {
            left: -1536.,
            top: -864.,
            right: 0.,
            bottom: 0.,
        };
        let mut a = WebPhysics::new(V::default(), Species::Jumping);
        let mut twin = a.clone();
        let mut counts = std::collections::BTreeSet::new();
        let mut previous = None;
        for generation in 1..=24 {
            let hub = a.reset_corner(b, Corner::TopRight, Species::DarwinBark);
            let reproducible = twin.reset_corner(b, Corner::TopRight, Species::DarwinBark);
            assert_eq!(a.pattern_id(), generation);
            assert!((hub - reproducible).len() < 0.001);
            if let Some(p) = previous {
                assert!((hub - p).len() >= 4.);
            }
            previous = Some(hub);
            let mut prior = None;
            while let Some(t) = a.next_target() {
                let v = a.route[a.step];
                assert!((twin.next_target().unwrap() - t).len() < 0.001);
                if let Some(p) = prior {
                    if !v.lay {
                        assert!(a
                            .strands
                            .iter()
                            .any(|s| (s.a == p && s.b == v.at) || (s.b == p && s.a == v.at)));
                    }
                }
                assert!(a.advance_at(t));
                assert!(twin.advance_at(t));
                prior = Some(v.at);
            }
            assert!(a.complete() && twin.complete());
            assert!(a.segments().count() >= 150);
            counts.insert(a.segments().count());
            assert_eq!(a.nodes.iter().filter(|p| p.pinned).count(), 3);
            // Before dynamic deformation, unrelated edges should not geometrically cross.
            for (i, s) in a.strands.iter().enumerate() {
                let x = a.nodes[s.a].p;
                let y = a.nodes[s.b].p;
                let side = |u: V, v: V, w: V| {
                    let d = v - u;
                    let e = w - u;
                    d.x * e.y - d.y * e.x
                };
                for t in &a.strands[i + 1..] {
                    if [s.a, s.b].contains(&t.a) || [s.a, s.b].contains(&t.b) {
                        continue;
                    }
                    let p = a.nodes[t.a].p;
                    let q = a.nodes[t.b].p;
                    let cross = side(x, y, p) * side(x, y, q) < -0.01
                        && side(p, q, x) * side(p, q, y) < -0.01;
                    assert!(
                        !cross,
                        "generation {generation} has crossing unrelated edges"
                    );
                }
            }
            let m = a.nodes[a.strands[0].m].p;
            assert!(a.grab(m));
            a.drag(m + V::new(400., 0.));
            a.release();
            assert!(a.has_damage());
            a.begin_repair();
            while let Some(t) = a.next_target() {
                assert!(a.advance_at(t));
            }
            assert!(a.complete());
            assert_eq!(a.pattern_id(), generation);
        }
        assert!(
            counts.len() >= 5,
            "too few different topologies: {counts:?}"
        );
    }

    fn line(capture: bool) -> (WebPhysics, usize) {
        let mut w = WebPhysics::new(V::default(), Species::Jumping);
        let a = w.node(V::new(-70., -20.), true);
        let b = w.node(V::new(70., -20.), true);
        w.nodes[a].active = true;
        w.nodes[b].active = true;
        w.connect(a, b, capture);
        let m = w.strands[0].m;
        (w, m)
    }
    #[test]
    fn silk_sags_under_weight_and_capture_material_is_more_compliant() {
        let mut measurements = vec![];
        for capture in [false, true] {
            let (mut unloaded, m) = line(capture);
            let far = V::new(5000., 5000.);
            for _ in 0..600 {
                unloaded.tick(1. / 60., far);
            }
            let rest = unloaded.nodes[m].p;
            assert!(rest.y > -19.98, "silk must sag: {rest:?}");
            let mut loaded = unloaded.clone();
            for _ in 0..300 {
                loaded.set_spider_load(Some((loaded.nodes[m].p, 0.8)));
                unloaded.tick(1. / 60., far);
                loaded.tick(1. / 60., far);
            }
            let sag = loaded.nodes[m].p.y - unloaded.nodes[m].p.y;
            assert!(
                sag > 1.0 && !loaded.has_damage(),
                "ordinary body contact should sag, not tear: {sag}"
            );
            measurements.push(sag);
            eprintln!("capture={capture} additional loaded sag={sag:.3}px");
            loaded.set_spider_load(None);
            for _ in 0..600 {
                loaded.tick(1. / 60., far);
            }
            let after = (loaded.nodes[m].p - unloaded.nodes[m].p).len();
            assert!(
                after < sag * 0.55 + 0.3,
                "load release should recover: {after} vs {sag}"
            );
            assert!(loaded
                .nodes
                .iter()
                .filter(|p| p.pinned)
                .all(|p| (p.p - p.home).len() < 0.001));
        }
        assert!(
            measurements[1] > measurements[0] * 1.1,
            "capture silk should stretch more: {measurements:?}"
        );
    }
    #[test]
    fn pluck_moves_connected_junction_and_energy_dissipates() {
        let mut w = WebPhysics::new(V::default(), Species::Jumping);
        let a = w.node(V::new(-95., 0.), true);
        let b = w.node(V::new(0., 0.), false);
        let c = w.node(V::new(95., 0.), true);
        for i in [a, b, c] {
            w.nodes[i].active = true;
        }
        w.connect(a, b, false);
        w.connect(b, c, false);
        let m = w.strands[0].m;
        let other = w.strands[1].m;
        let far = V::new(5000., 5000.);
        for _ in 0..600 {
            w.tick(1. / 60., far);
        }
        let mut control = w.clone();
        let before = w.nodes[other].p;
        assert!(w.pluck(w.nodes[m].p, V::new(0., 170.)));
        let mut propagated = 0.0_f32;
        for _ in 0..120 {
            w.tick(1. / 60., far);
            control.tick(1. / 60., far);
            propagated = propagated.max((w.nodes[other].p - control.nodes[other].p).len());
        }
        assert!(propagated > 0.05, "no motion propagated past junction");
        eprintln!("adjacent strand displaced {propagated:.3}px after pluck");
        for _ in 0..600 {
            w.tick(1. / 60., far);
            control.tick(1. / 60., far);
        }
        assert!((w.nodes[other].p - control.nodes[other].p).len() < propagated * 0.45 + 0.1);
        assert!((before - w.nodes[other].p).len() < 5.);
        assert!(w.vibration() < 0.05);
    }

    #[test]
    fn actual_off_midpoint_contact_pulls_recoils_and_stays_local() {
        let (mut w, m) = line(false);
        let far = V::new(5000., 5000.);
        for _ in 0..600 {
            w.tick(1. / 60., far);
        }
        let s = w.strands[0];
        let point = w.nodes[s.a].p.lerp(w.nodes[m].p, 0.42);
        let initial_middle = w.nodes[m].p;
        assert!(w.can_touch(point + V::new(0., 8.)));
        assert!(!w.can_touch(point + V::new(0., 40.)));
        assert!(!w.grab(far));
        assert!(w.disturbance().is_none());
        assert!(w.grab(point));
        let h = w.grip.expect("grabbed actual line").hit;
        assert_eq!(h.a, s.a);
        assert_eq!(h.b, m);
        assert!((h.t - 0.42).abs() < 0.005);
        let contact = w.contact_point(h);
        assert!((contact - point).len() < 0.01);
        w.drag(point + V::new(0., 13.));
        for _ in 0..30 {
            w.tick(1. / 60., far);
        }
        let deflection = (w.contact_point(h) - contact).len();
        assert!(deflection > 3., "physical grip displacement {deflection}");
        assert!(!w.has_damage());
        assert!((w.nodes[s.a].p - w.nodes[s.a].home).len() < 0.001);
        w.release();
        let source = w.disturbance().expect("actual release disturbance");
        assert!(source.1 > 0.08);
        for _ in 0..600 {
            w.tick(1. / 60., far);
        }
        assert!((w.nodes[m].p - initial_middle).len() < 1.5);
        assert!((w.contact_point(h) - contact).len() < deflection * 0.45);
        assert!(!w.has_damage());
        assert!(w.disturbance().is_none());
        eprintln!("off-center grip pulled contact {deflection:.2}px and recoiled");
    }
    #[test]
    fn click_release_is_real_pluck_and_fast_pointer_crossing_detected() {
        let (mut w, m) = line(false);
        let far = V::new(5000., 5000.);
        for _ in 0..600 {
            w.tick(1. / 60., far);
        }
        let cursor = w.nodes[m].p;
        let mut untouched = w.clone();
        assert!(w.grab(cursor));
        w.release();
        assert!(w.disturbance().is_some_and(|(_, v)| v > 0.4));
        w.tick(1. / 60., far);
        untouched.tick(1. / 60., far);
        assert!((w.nodes[m].p - untouched.nodes[m].p).len() > 0.3);
        let (mut crossed, m) = line(false);
        for _ in 0..600 {
            crossed.tick(1. / 60., far);
        }
        let p = crossed.nodes[m].p;
        crossed.tick(1. / 60., p - V::new(0., 45.));
        crossed.tick(1. / 60., p + V::new(0., 45.));
        assert!(crossed
            .disturbance()
            .is_some_and(|(q, v)| (q - p).len() < 10. && v > 0.04));
        assert!(crossed.grip.is_none());
        assert!(!crossed.has_damage());
    }

    #[test]
    fn deliberate_radial_probe_transmits_motion_without_external_alarm() {
        let (mut w, m) = line(false);
        let far = V::new(5000., 5000.);
        for _ in 0..600 {
            w.tick(1. / 60., far);
        }
        let point = w.nodes[m].p;
        let mut quiet = w.clone();
        assert!(w.self_probe(point));
        let velocity = w.nodes[m].p - w.nodes[m].old;
        assert!(velocity.len() > 0.1);
        assert!(w.self_probe(point)); // a second call in same frame doesn't add force
        assert!((w.nodes[m].p - w.nodes[m].old - velocity).len() < 0.001);
        assert!(w.vibration() > 0.1);
        assert!(w.disturbance().is_none());
        assert!(w.prey_signal().is_none());
        w.tick(1. / 60., far);
        quiet.tick(1. / 60., far);
        let motion = (w.nodes[m].p - quiet.nodes[m].p).len();
        assert!(motion > 0.08);
        assert!(!w.self_probe(far));
        assert!(!w.has_damage());
        for _ in 0..240 {
            w.tick(1. / 60., far);
        }
        assert!(w.vibration() < 0.05);
        eprintln!("self-probe generated {motion:.3}px strand movement, no external event");
    }
    #[test]
    fn virtual_prey_uses_only_adhesive_silk_and_preserves_pointer_signal() {
        let (mut radial, m) = line(false);
        let point = radial.nodes[m].p;
        assert!(radial.nearest_capture(point, 12.).is_none());
        assert!(!radial.prey_struggle(point, 1., 1.));
        assert!(radial.prey_signal().is_none());
        let (mut w, m) = line(true);
        let far = V::new(5000., 5000.);
        for _ in 0..600 {
            w.tick(1. / 60., far);
        }
        let point = w.nodes[m].p;
        assert!(w.nearest_capture(point, 10.).is_some());
        assert!(w.nearest_capture(far, 10.).is_none());
        // A cursor tap and a trapped insect can co-exist, but cannot impersonate each other.
        assert!(w.touch_at(w.nodes[w.strands[0].a].p.lerp(point, 0.25)));
        let external = w.disturbance().unwrap();
        assert!(w.prey_struggle(point, 1.2, 0.8));
        let prey = w.prey_signal().unwrap();
        assert!((prey.0 - point).len() < 0.01 && prey.1 > 0.1);
        let pointer = w.disturbance().unwrap();
        assert!((pointer.0 - external.0).len() < 0.001);
        assert!((pointer.1 - external.1).abs() < 0.001);
        let old = w.nodes[m].old;
        for _ in 0..100 {
            assert!(w.prey_struggle(point, 1.4, 1.));
        }
        assert!(
            (w.nodes[m].old - old).len() < 0.001,
            "pulse gate must prevent per-frame force amplification"
        );
        for _ in 0..360 {
            w.tick(1. / 60., far);
        }
        assert!(w.prey_signal().is_none() && w.disturbance().is_none());
        assert!(!w.has_damage());
    }
    #[test]
    fn static_held_tension_sustains_real_local_signal_then_decays() {
        let (mut w, m) = line(false);
        let far = V::new(5000., 5000.);
        for _ in 0..600 {
            w.tick(1. / 60., far);
        }
        let point = w.nodes[m].p;
        assert!(w.grab(point));
        w.drag(point + V::new(0., 29.));
        for _ in 0..240 {
            w.tick(1. / 60., far);
        }
        let (source, energy) = w
            .disturbance()
            .expect("tension should remain detectable without pointer movement");
        assert!(energy > 0.09 && (source - point).len() > 15.);
        assert!(!w.has_damage());
        w.release();
        for _ in 0..240 {
            w.tick(1. / 60., far);
        }
        assert!(w.disturbance().is_none());
    }

    #[test]
    fn swept_virtual_fly_hits_first_adhesive_line_not_support_or_near_miss() {
        let (mut support, _) = line(false);
        assert!(support
            .prey_impact(V::new(0., -80.), V::new(0., 80.))
            .is_none());
        let (mut w, m) = line(true);
        assert!(w.prey_impact(V::new(80., -80.), V::new(80., 80.)).is_none());
        assert!(w.prey_impact(V::new(0., -35.), V::new(0., -35.)).is_none());
        let a = w.node(V::new(-70., 40.), true);
        let b = w.node(V::new(70., 40.), true);
        w.nodes[a].active = true;
        w.nodes[b].active = true;
        w.connect(a, b, true);
        let grip = w
            .prey_impact(V::new(0., -80.), V::new(0., 80.))
            .expect("first sticky hit");
        let position = w.prey_position(grip).unwrap();
        assert!((position - w.nodes[m].p).len() < 0.001);
        assert!(w.prey_signal().is_some() && w.disturbance().is_none());
        assert!(w.prey_impact(V::new(0., 45.), V::new(0., 45.)).is_none());
        w.tick(1. / 60., V::new(5000., 5000.));
        let moved = w.prey_position(grip).unwrap();
        assert!((moved - position).len() > 0.1);
        assert!((moved - w.nodes[m].p).len() < 0.001);
        eprintln!(
            "actual fly impact deformed its retained attachment by {:.3}px",
            (moved - position).len()
        );
        assert!(!w.secure_prey(grip, moved + V::new(0., 40.)));
        assert!(w.secure_prey(grip, moved + V::new(0., 12.)));
        assert!(!w.struggle_gripped(grip, 1., 1.));
        assert!(w.prey_signal().is_none());
        w.release_prey(grip);
        assert!(w.prey_position(grip).is_none());
    }
    #[test]
    fn broken_or_rebuilt_silk_cannot_resurrect_old_prey_grip() {
        let (mut w, m) = line(true);
        let point = w.nodes[m].p;
        let grip = w
            .prey_impact(point + V::new(0., 5.), point + V::new(0., 5.))
            .expect("direct drop close to silk");
        assert!(w.prey_position(grip).is_some());
        assert!(w.struggle_gripped(grip, 1., 1.));
        assert!(w.grab(point));
        w.drag(point + V::new(0., 400.));
        w.release();
        assert!(w.has_damage());
        assert!(w.prey_position(grip).is_none());
        w.begin_repair();
        while let Some(t) = w.next_target() {
            assert!(w.advance_at(t));
        }
        assert!(!w.has_damage());
        assert!(w.prey_position(grip).is_none());
        let new = w.prey_impact(point, point).unwrap();
        assert_ne!(grip, new);
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1536.,
            bottom: 864.,
        };
        w.reset_corner(b, Corner::BottomRight, Species::DarwinBark);
        assert!(w.prey_position(new).is_none());
    }
    #[test]
    fn unsecured_virtual_prey_eventually_escapes_and_secured_one_waits() {
        let (mut w, m) = line(true);
        let point = w.nodes[m].p;
        let grip = w.prey_impact(point, point).unwrap();
        let mut secured = w.clone();
        assert!(secured.secure_prey(grip, point));
        let far = V::new(5000., 5000.);
        for _ in 0..2400 {
            w.tick(1. / 60., far);
            secured.tick(1. / 60., far);
        }
        assert!(w.prey_position(grip).is_none());
        assert!(secured.prey_position(grip).is_some());
        assert!(w.prey_signal().is_none());
        assert!(!w.has_damage() && !secured.has_damage());
        secured.release_prey(grip);
        assert!(secured.prey_position(grip).is_none());
    }
}

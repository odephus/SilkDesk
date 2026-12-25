//! Tiny CPU orthographic renderer for the original Blender-authored
//! mesh. Triangle geometry is loaded once from the SDM1 interchange asset;
//! each limb instance is transformed from its live IK endpoints every frame.
//! Color and normal interpolation, depth buffering, and 2x2 multisampling
//! turn the actual mesh (not a pre-rendered sprite) into a premultiplied DIB.
use crate::sim::{Species, V};
use std::sync::OnceLock;

const SIDE: usize = 256;
const AA: usize = 2;
const RASTER: usize = SIDE * AA;
const TILT: f32 = 0.38;
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct P3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl P3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn from_xy(p: V, z: f32) -> Self {
        Self::new(p.x, p.y, z)
    }
    fn add(self, p: Self) -> Self {
        Self::new(self.x + p.x, self.y + p.y, self.z + p.z)
    }
    fn sub(self, p: Self) -> Self {
        Self::new(self.x - p.x, self.y - p.y, self.z - p.z)
    }
    fn mul(self, k: f32) -> Self {
        Self::new(self.x * k, self.y * k, self.z * k)
    }
    fn dot(self, p: Self) -> f32 {
        self.x * p.x + self.y * p.y + self.z * p.z
    }
    fn cross(self, p: Self) -> Self {
        Self::new(
            self.y * p.z - self.z * p.y,
            self.z * p.x - self.x * p.z,
            self.x * p.y - self.y * p.x,
        )
    }
    fn norm(self) -> Self {
        self.mul(1. / self.dot(self).sqrt().max(0.00001))
    }
    fn finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}
#[derive(Clone, Copy)]
struct Vertex {
    p: P3,
    n: P3,
    c: [u8; 4],
}
struct Mesh {
    vertices: Vec<Vertex>,
    triangles: Vec<[usize; 3]>,
}
struct Model {
    parts: [Mesh; 4],
}
static DARWIN: OnceLock<Option<Model>> = OnceLock::new();
static WOLF: OnceLock<Option<Model>> = OnceLock::new();
static JUMPING: OnceLock<Option<Model>> = OnceLock::new();
const DARWIN_BYTES: &[u8] = include_bytes!("../assets/darwin/darwin.sdm");
const WOLF_BYTES: &[u8] = include_bytes!("../assets/wolf/wolf.sdm");
const JUMPING_BYTES: &[u8] = include_bytes!("../assets/jumping/jumping.sdm");
fn model_bytes(species: Species) -> &'static [u8] {
    match species {
        Species::Wolf => WOLF_BYTES,
        Species::DarwinBark => DARWIN_BYTES,
        Species::Jumping => JUMPING_BYTES,
    }
}
fn model(species: Species) -> Option<&'static Model> {
    let cache = match species {
        Species::Wolf => &WOLF,
        Species::DarwinBark => &DARWIN,
        Species::Jumping => &JUMPING,
    };
    cache
        .get_or_init(|| Model::load(model_bytes(species)))
        .as_ref()
}

// The SDH1 guide sidecars are exported from the original Blender-authored
// surfaces. They preserve root attachment, model-local shaft direction,
// thickness, pigmentation and opacity. No screen-space random hair dots.
#[derive(Clone, Copy)]
struct Seta {
    root: P3,
    tip: P3,
    radius: f32,
    color: [u8; 4],
}
struct SetaModel {
    parts: [Vec<Seta>; 4],
}
static DARWIN_SETAE: OnceLock<Option<SetaModel>> = OnceLock::new();
static WOLF_SETAE: OnceLock<Option<SetaModel>> = OnceLock::new();
static JUMPING_SETAE: OnceLock<Option<SetaModel>> = OnceLock::new();
const DARWIN_HAIR: &[u8] = include_bytes!("../assets/darwin/darwin.sdh");
const WOLF_HAIR: &[u8] = include_bytes!("../assets/wolf/wolf.sdh");
const JUMPING_HAIR: &[u8] = include_bytes!("../assets/jumping/jumping.sdh");
fn setae_bytes(species: Species) -> &'static [u8] {
    match species {
        Species::Wolf => WOLF_HAIR,
        Species::DarwinBark => DARWIN_HAIR,
        Species::Jumping => JUMPING_HAIR,
    }
}
fn setae_model(species: Species) -> Option<&'static SetaModel> {
    let cache = match species {
        Species::Wolf => &WOLF_SETAE,
        Species::DarwinBark => &DARWIN_SETAE,
        Species::Jumping => &JUMPING_SETAE,
    };
    cache
        .get_or_init(|| SetaModel::load(setae_bytes(species)))
        .as_ref()
}
impl SetaModel {
    fn load(data: &[u8]) -> Option<Self> {
        let mut r = Reader { data, at: 0 };
        if r.take::<4>()? != *b"SDH1" || r.u32()? != 4 {
            return None;
        }
        let mut parts: [Option<Vec<Seta>>; 4] = std::array::from_fn(|_| None);
        for _ in 0..4 {
            let part = r.u32()? as usize;
            let count = r.u32()? as usize;
            if part >= 4 || parts[part].is_some() || !(1..=20_000).contains(&count) {
                return None;
            }
            let mut guides = Vec::with_capacity(count);
            for _ in 0..count {
                let root = r.p3()?;
                let tip = r.p3()?;
                let radius = r.f32()?;
                let color = r.take()?;
                let d = tip.sub(root);
                if !root.finite()
                    || !tip.finite()
                    || !radius.is_finite()
                    || radius <= 0.
                    || radius > 1.
                    || root.dot(root) > 100_000.
                    || !(0.0000001..=25.).contains(&d.dot(d))
                {
                    return None;
                }
                guides.push(Seta {
                    root,
                    tip,
                    radius,
                    color,
                });
            }
            parts[part] = Some(guides);
        }
        if r.at != data.len() {
            return None;
        }
        let [a, b, c, d] = parts;
        Some(Self {
            parts: [a?, b?, c?, d?],
        })
    }
    fn assembled_count(&self) -> usize {
        self.parts[0].len() + 8 * (self.parts[1].len() + self.parts[2].len() + self.parts[3].len())
    }
}
#[cfg(test)]
pub(super) fn physical_setae_count(species: Species) -> usize {
    setae_model(species).map_or(0, SetaModel::assembled_count)
}
#[derive(Clone, Copy)]
struct WorldSeta {
    root: P3,
    tip: P3,
    radius: f32,
    color: [u8; 4],
}
impl WorldSeta {
    fn depth(self) -> f32 {
        (self.root.z + self.tip.z + TILT * (self.root.y + self.tip.y)) * 0.5
    }
    fn from_guide(
        guide: Seta,
        transform: &impl Fn(P3) -> P3,
        scale: f32,
        species: Species,
    ) -> Self {
        let root = transform(guide.root);
        let tip = transform(guide.tip);
        // The actual Darwin setae are short, flat pale scales. At desktop
        // scale those shafts almost disappear between pixel samples. A
        // restrained display exaggeration reveals their physical silhouette
        // while keeping them shorter than the wolf/jumping spider coat.
        let (length, width) = if species == Species::DarwinBark {
            (1.48, 1.23)
        } else {
            (1., 1.)
        };
        Self {
            root,
            tip: root.add(tip.sub(root).mul(length)),
            radius: guide.radius * scale * width,
            color: guide.color,
        }
    }
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let end = self.at.checked_add(N)?;
        let bytes = self.data.get(self.at..end)?.try_into().ok()?;
        self.at = end;
        Some(bytes)
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take()?))
    }
    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.take()?))
    }
    fn p3(&mut self) -> Option<P3> {
        Some(P3::new(self.f32()?, self.f32()?, self.f32()?))
    }
}
impl Model {
    fn load(data: &[u8]) -> Option<Self> {
        let mut r = Reader { data, at: 0 };
        if r.take::<4>()? != *b"SDM1" || r.u32()? != 4 {
            return None;
        }
        let mut parts: [Option<Mesh>; 4] = std::array::from_fn(|_| None);
        for _ in 0..4 {
            let id = r.u32()? as usize;
            let nv = r.u32()? as usize;
            let ni = r.u32()? as usize;
            if id >= 4
                || parts[id].is_some()
                || !(3..=100_000).contains(&nv)
                || ni < 3
                || !ni.is_multiple_of(3)
                || ni > 600_000
            {
                return None;
            }
            let mut vertices = Vec::with_capacity(nv);
            for _ in 0..nv {
                let p = r.p3()?;
                let n = r.p3()?;
                let c = r.take()?;
                if !p.finite() || !n.finite() || p.dot(p) > 1_000_000. || n.dot(n) < 0.000001 {
                    return None;
                }
                vertices.push(Vertex { p, n: n.norm(), c });
            }
            let mut triangles = Vec::with_capacity(ni / 3);
            for _ in 0..ni / 3 {
                let t = [r.u32()? as usize, r.u32()? as usize, r.u32()? as usize];
                if t.iter().any(|&i| i >= nv) {
                    return None;
                }
                triangles.push(t);
            }
            parts[id] = Some(Mesh {
                vertices,
                triangles,
            });
        }
        if r.at != data.len() {
            return None;
        }
        let [a, b, c, d] = parts;
        Some(Self {
            parts: [a?, b?, c?, d?],
        })
    }
}

pub(super) fn tilt_vector(p: P3, roll: f32, pitch: f32) -> P3 {
    let (rs, rc) = roll.sin_cos();
    let v = P3::new(p.x, p.y * rc - p.z * rs, p.y * rs + p.z * rc);
    let (ps, pc) = pitch.sin_cos();
    P3::new(v.x * pc + v.z * ps, v.y, -v.x * ps + v.z * pc)
}
pub(super) fn tilt_point(p: P3, roll: f32, pitch: f32) -> P3 {
    let pivot = P3::new(-3.8, 0., 6.);
    pivot.add(tilt_vector(p.sub(pivot), roll, pitch))
}
pub(super) fn projected(p: P3) -> V {
    V::new(p.x, p.y - TILT * p.z)
}
pub(super) fn available(species: Species) -> bool {
    model(species).is_some()
}
/// Real articulated leg solver. The two hinges represent femur–patella
/// and tibia–metatarsus; cuticle links remain nearly rigid. Pole vectors
/// rotate with the animal and never derive their side from the moving toe.
/// This avoids knee flips at yaw reversals or when a foot tucks inward.
pub(super) struct LegIk {
    pub species: Species,
    pub index: usize,
    pub root: P3,
    pub toe: P3,
    pub nominal: f32,
    pub heading: f32,
    pub gait: f32,
    pub floor: f32,
    pub suspension: f32,
}
pub(super) struct SolvedLeg {
    pub points: [P3; 4],
    pub hinge_axis: P3,
}
fn plane_direction(axis: P3, pole: P3) -> P3 {
    let projected = pole.sub(axis.mul(pole.dot(axis)));
    if projected.dot(projected) > 0.00001 {
        projected.norm()
    } else {
        let up = P3::new(0., 0., 1.);
        let alt = up.sub(axis.mul(up.dot(axis)));
        if alt.dot(alt) > 0.00001 {
            alt.norm()
        } else {
            P3::new(1., 0., 0.)
        }
    }
}
pub(super) fn solve_leg(ik: LegIk) -> SolvedLeg {
    let root = ik.root;
    let toe = ik.toe;
    let pair = ik.index % 4;
    let side = if ik.index < 4 { -1. } else { 1. };
    let nominal = ik.nominal.max(1.);
    let (femur, tibia, meta) = match ik.species {
        Species::Wolf => (0.51, 0.44, 0.23),
        Species::DarwinBark => (0.50, 0.45, 0.23),
        Species::Jumping => {
            if pair == 0 {
                (0.54, 0.42, 0.23)
            } else {
                (0.51, 0.44, 0.23)
            }
        }
    };
    let mut f = femur * nominal;
    let mut t = tibia * nominal;
    let mut m = meta * nominal;
    let delta = toe.sub(root);
    let d = delta.dot(delta).sqrt().max(0.0001);
    let axis = delta.mul(1. / d);
    // Stable body-local hinge side. Up-and-out orientation is anatomically
    // appropriate for femur elevation; front/rear pairs splay differently.
    let local = V::new(if pair < 2 { 0.36 } else { -0.29 }, side * 0.71).rot(ik.heading);
    let pole = P3::from_xy(local, 0.72 + 0.28 * ik.suspension.clamp(0., 1.));
    let bend = plane_direction(axis, pole);
    let frame = axis.cross(bend).norm();
    // The distal hinge flexes a little more on recovery and suspended tuck.
    // Compute its effective span so the two-link triangle still solves when
    // a toe retracts close to its coxa.
    let flex = 0.95 - 0.035 * ik.gait.clamp(0., 1.) - 0.06 * ik.suspension.clamp(0., 1.);
    let mut lower = ((t + m) * flex)
        .min(f + d * 0.97)
        .max((t - m).abs() + 0.002);
    // At maximal extension preserve the exact actual toe. Scaling occurs
    // solely if a target leaves the physical workspace; no arbitrary per-axis
    // elongation or hard snaps. Stance planner constrains ordinary strides.
    let expand = (d / (f + lower).max(0.01) * 1.0002).max(1.);
    f *= expand;
    t *= expand;
    m *= expand;
    lower *= expand;
    let along = ((f * f - lower * lower + d * d) / (2. * d)).clamp(-f, f);
    let height = (f * f - along * along).max(0.).sqrt();
    let knee = root.add(axis.mul(along)).add(bend.mul(height));
    let distal = toe.sub(knee);
    let dl = distal.dot(distal).sqrt().max(0.0001);
    let da = distal.mul(1. / dl);
    let lower_pole = P3::from_xy(local * 0.30, -0.92);
    let db = plane_direction(da, lower_pole);
    // Correct second anatomical hinge instead of interpolating a hock as a
    // straight sprite segment. Keep it above the supporting plane.
    let a2 = ((t * t - m * m + dl * dl) / (2. * dl)).clamp(-t, t);
    let h2 = (t * t - a2 * a2).max(0.).sqrt();
    let mut hock = knee.add(da.mul(a2)).add(db.mul(h2));
    hock.z = hock.z.max(ik.floor + 0.12);
    SolvedLeg {
        points: [root, knee, hock, toe],
        hinge_axis: frame,
    }
}

/// Body rotation and real 3D joint endpoints in desktop-local pixel units.
/// Each leg has a coxa, femur-knee, metatarsal-hock, and tarsal toe.
pub(super) struct Pose {
    pub species: Species,
    pub legs: [[P3; 4]; 8],
    pub hinge_axes: [P3; 8],
    pub body_offset: f32,
    pub palp_activity: f32,
    pub palp_phase: f32,
    pub palp_bias: f32,
    pub brush_touch: Option<V>,
    pub brush_strength: f32,
    pub scale: f32,
    pub elevation: f32,
    pub head_yaw: f32,
    pub abdomen_yaw: f32,
    pub roll: f32,
    pub pitch: f32,
}
// Microtexture is evaluated in original mesh coordinates (not buffer pixels),
// so it travels with a turning segment, preserves authored pigments, and
// does not flicker randomly between animation frames.
fn grain3(p: P3, seed: u32) -> f32 {
    let x = p.x.floor() as i32;
    let y = p.y.floor() as i32;
    let z = p.z.floor() as i32;
    let smooth = |v: f32| {
        let t = v - v.floor();
        t * t * (3. - 2. * t)
    };
    let (tx, ty, tz) = (smooth(p.x), smooth(p.y), smooth(p.z));
    let hash = |x: i32, y: i32, z: i32| {
        let mut h = (x as u32).wrapping_mul(0x85ebca6b)
            ^ (y as u32).wrapping_mul(0xc2b2ae35)
            ^ (z as u32).wrapping_mul(0x9e3779b9)
            ^ seed;
        h ^= h >> 16;
        h = h.wrapping_mul(0x7feb352d);
        h ^= h >> 15;
        h = h.wrapping_mul(0x846ca68b);
        h ^= h >> 16;
        (h >> 8) as f32 / 16_777_216.
    };
    let mix = |a, b, t| a + (b - a) * t;
    let a = mix(
        mix(hash(x, y, z), hash(x + 1, y, z), tx),
        mix(hash(x, y + 1, z), hash(x + 1, y + 1, z), tx),
        ty,
    );
    let b = mix(
        mix(hash(x, y, z + 1), hash(x + 1, y, z + 1), tx),
        mix(hash(x, y + 1, z + 1), hash(x + 1, y + 1, z + 1), tx),
        ty,
    );
    mix(a, b, tz)
}
#[derive(Clone, Copy)]
struct Material {
    part: usize,
    seed: u32,
}
fn eye_region(species: Species, p: P3) -> bool {
    // Exact authored lens positions, mirrored left/right. Only the smooth
    // cornea receives narrow specular reflection; adjacent setae stay matte.
    let p = P3::new(p.x, p.y.abs(), p.z);
    let ellipsoid = |(x, y, z, rx, ry, rz): (f32, f32, f32, f32, f32, f32)| {
        ((p.x - x) / rx).powi(2) + ((p.y - y) / ry).powi(2) + ((p.z - z) / rz).powi(2) < 1.32
    };
    let lens = |(x, y, z, rx, ry, rz): (f32, f32, f32, f32, f32, f32)| {
        ellipsoid((x + rx * 0.29, y, z + rz * 0.16, rx, ry, rz))
    };
    match species {
        Species::Wolf => [
            (17.25, 1.15, 9.5, 0.59, 0.58, 0.62),
            (16.5, 3.2, 9.85, 0.68, 0.65, 0.69),
            (14.6, 2.50, 12.6, 1.70, 1.47, 1.59),
            (10.8, 5.4, 12.8, 1.06, 0.98, 1.),
        ]
        .into_iter()
        .any(lens),
        Species::Jumping => [
            (16.05, 2.85, 13.2, 2.65, 2.62, 2.95),
            (14.7, 7.05, 12.75, 1.75, 1.60, 1.9),
            (9.20, 8.8, 15.4, 0.68, 0.70, 0.73),
            (4.5, 8.65, 14.6, 1.05, 1.01, 1.1),
        ]
        .into_iter()
        .any(lens),
        Species::DarwinBark => [
            (12.13, 1.10, 10.34, 0.64),
            (12.08, 2.50, 9.82, 0.48),
            (10.55, 1.20, 11.60, 0.49),
            (10.4, 3.12, 10.66, 0.52),
        ]
        .into_iter()
        .any(|(x, y, z, r)| ellipsoid((x + 0.26, y, z + 0.29, r * 0.94, r * 0.94, r * 0.94))),
    }
}

#[derive(Clone, Copy)]
struct RasterVertex {
    xy: V,
    depth: f32,
    normal: P3,
    object: P3,
    c: [f32; 4],
}
struct Surface {
    species: Species,
    depth: Vec<f32>,
    pixels: Vec<u32>,
}
impl Surface {
    fn new(species: Species) -> Self {
        Self {
            species,
            depth: vec![f32::NEG_INFINITY; RASTER * RASTER],
            pixels: vec![0; RASTER * RASTER],
        }
    }
    fn shade(&self, normal: P3, object: P3, c: [f32; 4], material: Material) -> [f32; 3] {
        let mut n = normal.norm();
        let is_eye = material.part == 0 && eye_region(self.species, object);
        let is_jaw = material.part == 0
            && self.species == Species::Jumping
            && object.x > 13.5
            && object.z < 9.0
            && object.y.abs() < 4.3
            && c[1] > c[0] * 1.12;
        let light = P3::new(-0.40, -0.52, 0.75);
        let view = P3::new(0., 0.355, 0.935);
        let half = P3::new(-0.229, -0.094, 0.969).norm();
        let mut gain = 1.;
        let mut scattering = 0.;
        let (ambient, diffuse_power, specular, exponent, rim) = if is_eye {
            (0.38, 0.62, 105., 54, 6.0)
        } else if is_jaw {
            (0.45, 0.77, 30., 34, 4.0)
        } else {
            let seed = material.seed;
            let detail = grain3(object.mul(1.55), seed + 19);
            let fibers = grain3(
                P3::new(object.x * 0.64, object.y * 2.9, object.z * 2.3),
                seed + 81,
            );
            let pigment = grain3(object.mul(0.48), seed + 123);
            let mean = (c[0] + c[1] + c[2]) / 3.;
            // Pigment and setal fibers vary on continuous material coordinates.
            // Modulation is intentionally less on very light patches to
            // preserve the artist-authored contrast/markings.
            let (rough, base, energy, gloss, sheen) = match self.species {
                Species::Wolf => (0.12, 0.49, 0.72, 7., 6.3),
                Species::DarwinBark => (0.16, 0.46, 0.74, 8., 6.0),
                Species::Jumping => (0.18, 0.49, 0.70, 5., 8.4),
            };
            gain = 0.94 + (pigment - 0.44) * rough + (detail - 0.5) * rough * 0.58;
            let bright = ((fibers - 0.58) * 2.25).max(0.);
            scattering = bright * (if mean > 90. { 12. } else { 4.0 });
            // Very small normal perturbations evoke directional fine hairs
            // rather than a uniformly blurred vertex-colored plastic skin.
            n = n
                .add(P3::new(
                    (fibers - 0.5) * 0.11,
                    (detail - 0.5) * 0.11,
                    (pigment - 0.5) * 0.045,
                ))
                .norm();
            (base, energy, gloss, 21, sheen)
        };
        let lambert = n.dot(light).max(0.);
        let diffuse = (ambient + diffuse_power * lambert).sqrt();
        let spec = specular * n.dot(half).max(0.).powi(exponent);
        let edge = (1. - n.dot(view).abs()).max(0.);
        let rim_light = rim * edge.powi(2) + scattering * (0.35 + 0.65 * edge);
        [0, 1, 2].map(|i| (c[i] * gain * diffuse + spec + rim_light + 1.3).clamp(0., 255.))
    }
    fn project(p: P3, n: P3, object: P3, c: [u8; 4]) -> RasterVertex {
        RasterVertex {
            xy: V::new(p.x * AA as f32, (p.y - TILT * p.z) * AA as f32),
            depth: p.z + TILT * p.y,
            normal: n,
            object,
            c: c.map(f32::from),
        }
    }

    fn triangle(&mut self, a: RasterVertex, b: RasterVertex, c: RasterVertex, material: Material) {
        let ab = b.xy - a.xy;
        let ac = c.xy - a.xy;
        let cross = |p: V, q: V| p.x * q.y - p.y * q.x;
        let det = cross(ab, ac);
        if det.abs() < 0.00001 {
            return;
        }
        let inv = 1. / det;
        let x0 = (a.xy.x.min(b.xy.x).min(c.xy.x).floor() as i32).max(0);
        let x1 = (a.xy.x.max(b.xy.x).max(c.xy.x).ceil() as i32).min(RASTER as i32 - 1);
        let y0 = (a.xy.y.min(b.xy.y).min(c.xy.y).floor() as i32).max(0);
        let y1 = (a.xy.y.max(b.xy.y).max(c.xy.y).ceil() as i32).min(RASTER as i32 - 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let p = V::new(x as f32 + 0.5, y as f32 + 0.5) - a.xy;
                let u = cross(p, ac) * inv;
                let v = cross(ab, p) * inv;
                let w = 1. - u - v;
                if u < -0.00001 || v < -0.00001 || w < -0.00001 {
                    continue;
                }
                let z = a.depth * w + b.depth * u + c.depth * v;
                let idx = y as usize * RASTER + x as usize;
                if z <= self.depth[idx] {
                    continue;
                }
                let alpha = (a.c[3] * w + b.c[3] * u + c.c[3] * v).clamp(0., 255.);
                if alpha <= 0.1 {
                    continue;
                }
                self.depth[idx] = z;
                let color = [0, 1, 2, 3].map(|i| a.c[i] * w + b.c[i] * u + c.c[i] * v);
                let normal = a.normal.mul(w).add(b.normal.mul(u)).add(c.normal.mul(v));
                let object = a.object.mul(w).add(b.object.mul(u)).add(c.object.mul(v));
                let lit = self.shade(normal, object, color, material);
                let channel = |i: usize| (lit[i] * alpha / 255.).clamp(0., alpha).round() as u32;
                self.pixels[idx] =
                    (alpha.round() as u32) << 24 | channel(0) << 16 | channel(1) << 8 | channel(2);
            }
        }
    }
    fn instance(&mut self, m: &Mesh, material: Material, map: impl Fn(Vertex) -> (P3, P3)) {
        let vertices = m
            .vertices
            .iter()
            .map(|&v| {
                let (p, n) = map(v);
                Self::project(
                    p,
                    n,
                    if material.part == 0 {
                        v.p
                    } else {
                        P3::new(v.p.x * 16., v.p.y * 2.0, v.p.z * 2.0)
                    },
                    v.c,
                )
            })
            .collect::<Vec<_>>();
        for [a, b, c] in &m.triangles {
            self.triangle(vertices[*a], vertices[*b], vertices[*c], material);
        }
    }

    /// Hair shaft drawn after every triangle, using the exact same camera
    /// and depth field. Back-to-front ordering approximates transparency
    /// between adjacent fibers while opaque cuticle hides the far-side hairs.
    fn seta(&mut self, h: WorldSeta) {
        let project = |p: P3| V::new(p.x * AA as f32, (p.y - TILT * p.z) * AA as f32);
        let a = project(h.root);
        let b = project(h.tip);
        let za = h.root.z + TILT * h.root.y;
        let zb = h.tip.z + TILT * h.tip.y;
        let d = b - a;
        let d2 = (d.x * d.x + d.y * d.y).max(0.000001);
        let length = d2.sqrt();
        // A subpixel shaft carries energy even if its center misses one
        // multisample. Footprint compensation keeps tiny scales from turning
        // into chunky outlines or bright floating particles.
        let actual = h.radius * AA as f32;
        let radius = actual.max(0.23);
        let width_comp = (actual / radius).clamp(0.50, 1.);
        let view_comp = (length / 0.55).clamp(0.20, 1.);
        let opacity = h.color[3] as f32 / 255. * width_comp * view_comp;
        let bound = radius + 0.75;
        let x0 = ((a.x.min(b.x) - bound).floor() as i32).max(0);
        let y0 = ((a.y.min(b.y) - bound).floor() as i32).max(0);
        let x1 = ((a.x.max(b.x) + bound).ceil() as i32).min(RASTER as i32 - 1);
        let y1 = ((a.y.max(b.y) + bound).ceil() as i32).min(RASTER as i32 - 1);
        let tangent = h.tip.sub(h.root).norm();
        let diffuse = 0.87 + 0.19 * (1. - tangent.dot(P3::new(-0.40, -0.52, 0.75)).abs());
        let tip_light = match self.species {
            Species::DarwinBark => 16.,
            Species::Wolf => 13.,
            Species::Jumping => 11.,
        };
        for y in y0..=y1 {
            for x in x0..=x1 {
                let p = V::new(x as f32 + 0.5 - a.x, y as f32 + 0.5 - a.y);
                let t = ((p.x * d.x + p.y * d.y) / d2).clamp(0., 1.);
                let q = p - d * t;
                let shaft = radius * (1. - 0.88 * t).max(0.12).sqrt();
                let coverage = (shaft + 0.58 - q.len()).clamp(0., 1.);
                if coverage <= 0. {
                    continue;
                }
                let depth = za + (zb - za) * t;
                let i = y as usize * RASTER + x as usize;
                if depth < self.depth[i] - 0.055 {
                    continue;
                }
                let a8 = (opacity * coverage * 255. + 0.5) as u32;
                if a8 == 0 {
                    continue;
                }
                let old = self.pixels[i];
                let inv = 255 - a8;
                let pigment = |channel: usize| {
                    ((h.color[channel] as f32) * diffuse * (0.86 + 0.14 * t) + tip_light * t)
                        .clamp(0., 255.) as u32
                };
                let blend = |channel: usize, shift: u32| {
                    ((pigment(channel) * a8) + (((old >> shift) & 255) * inv) + 127) / 255
                };
                let alpha = a8 + (((old >> 24) * inv + 127) / 255);
                self.pixels[i] = alpha << 24 | blend(0, 16) << 16 | blend(1, 8) << 8 | blend(2, 0);
            }
        }
    }

    fn resolve(self) -> Vec<u32> {
        let mut out = vec![0; SIDE * SIDE];
        for y in 0..SIDE {
            for x in 0..SIDE {
                let mut sums = [0u32; 4];
                for dy in 0..AA {
                    for dx in 0..AA {
                        let pixel = self.pixels[(y * AA + dy) * RASTER + x * AA + dx];
                        for (i, sum) in sums.iter_mut().enumerate() {
                            *sum += (pixel >> (i * 8)) & 255;
                        }
                    }
                }
                let mut pixel = 0u32;
                for (i, sum) in sums.into_iter().enumerate() {
                    pixel |= ((sum + (AA * AA / 2) as u32) / (AA * AA) as u32) << (i * 8);
                }
                out[y * SIDE + x] = pixel;
            }
        }
        out
    }
}

// A palp is part of exported cephalothorax detail. Local, continuous
// deformation restricted to lateral mouth appendages gives a slight
// exploratory or feeding movement while leaving actual eyes, jaw and
// spinnerets in their proper anatomical locations. Setae use this same map.
fn palp_point(p: P3, pose: &Pose) -> P3 {
    if pose.palp_activity <= 0.001 {
        return p;
    }
    let (x0, side_center, side_range, z_center, z_range) = match pose.species {
        Species::Wolf => (12.4, 4.65, 2.65, 7.0, 3.1),
        Species::DarwinBark => (10.3, 4.20, 2.55, 6.5, 2.85),
        Species::Jumping => (12.0, 5.25, 2.80, 7.0, 2.9),
    };
    let gate_x = ((p.x - x0) / 4.).clamp(0., 1.);
    let gate_y = (1. - ((p.y.abs() - side_center) / side_range).abs()).clamp(0., 1.);
    let gate_z = (1. - ((p.z - z_center) / z_range).abs()).clamp(0., 1.);
    let weight = pose.palp_activity * gate_x * gate_y * gate_z;
    if weight <= 0.001 {
        return p;
    }
    let sign = if p.y < 0. { -1. } else { 1. };
    let rhythm = (pose.palp_phase + sign * 0.95).sin();
    let aim = (1. + sign * pose.palp_bias * 0.36).clamp(0.55, 1.4);
    P3::new(
        p.x + weight * rhythm * 0.44,
        p.y + sign * weight * (0.48 + rhythm * 0.27) * aim,
        p.z + weight * (rhythm * 0.22 + 0.16),
    )
}
fn brush_setae(fibers: &mut [WorldSeta], touch: Option<V>, strength: f32) {
    let Some(touch) = touch else { return };
    if strength <= 0.001 {
        return;
    }
    // The virtual body receives a gentle tactile response near the sampled
    // pointer. Roots remain fixed on their actual triangles/segments; only
    // shaft directions deflect locally away from the contact. No input or
    // system pointer changes.
    for fiber in fibers {
        let d = projected(fiber.root) - touch;
        let distance = d.len();
        let effect = (1. - distance / 8.3).clamp(0., 1.) * strength;
        if effect <= 0.001 {
            continue;
        }
        let old = fiber.tip.sub(fiber.root);
        let len = old.dot(old).sqrt();
        let away = d.norm();
        let bend =
            old.add(P3::new(away.x * len * 0.75, away.y * len * 0.75, -len * 0.36).mul(effect));
        fiber.tip = fiber.root.add(bend.norm().mul(len));
    }
}

/// Render live mesh instances. Invalid model assets fail closed, returning
/// None so caller preserves the original procedural renderer as a fallback.
pub(super) fn paint(
    pose: &Pose,
    body_map: &impl Fn(V) -> V,
    include_setae: bool,
) -> Option<Vec<u32>> {
    let model = model(pose.species)?;
    let mut surf = Surface::new(pose.species);
    let hair = if include_setae {
        setae_model(pose.species)
    } else {
        None
    };
    let mut world_setae = Vec::with_capacity(hair.map_or(0, SetaModel::assembled_count));
    let z = pose.scale;
    for (i, knots) in pose.legs.iter().enumerate() {
        for j in 0..3 {
            let a = knots[j];
            let b = knots[j + 1];
            let delta = b.sub(a);
            let l = delta.dot(delta).sqrt();
            if l < 0.004 {
                continue;
            }
            let along = delta.mul(1. / l);
            let frame = pose.hinge_axes[i];
            let side = plane_direction(along, frame);
            let up = along.cross(side).norm();
            // Organic taper is already modeled in the canonical meshes.
            // Distinct leg pair and segment dimensions prevent uniform tubes.
            let pair = i % 4;
            let (radii, pairs, flatten) = match pose.species {
                Species::DarwinBark => (
                    [2.16, 1.48, 0.89],
                    [1.06, 1.00, 0.83, 0.95],
                    [0.80, 0.69, 0.83],
                ),
                Species::Wolf => (
                    [2.53, 1.79, 1.02],
                    [1.03, 0.96, 0.87, 0.94],
                    [0.86, 0.78, 0.86],
                ),
                Species::Jumping => (
                    [3.07, 2.17, 1.22],
                    [1.13, 0.87, 0.79, 0.94],
                    [0.92, 0.87, 0.91],
                ),
            };
            let radius = radii[j] * pairs[pair] * z;
            let vertical = radius * flatten[j];

            let position = |p: P3| {
                a.add(along.mul(p.x * l))
                    .add(side.mul(p.y * radius))
                    .add(up.mul(p.z * vertical))
            };
            if let Some(hair) = hair {
                world_setae.extend(hair.parts[j + 1].iter().copied().map(|guide| {
                    WorldSeta::from_guide(
                        guide,
                        &position,
                        (radius * vertical).sqrt(),
                        pose.species,
                    )
                }));
            }

            surf.instance(
                &model.parts[j + 1],
                Material {
                    part: j + 1,
                    seed: ((i * 311 + j * 67) as u32 + 31),
                },
                |v| {
                    let p = position(v.p);
                    let n = along
                        .mul(v.n.x / l)
                        .add(side.mul(v.n.y / radius))
                        .add(up.mul(v.n.z / vertical));
                    (p, n)
                },
            );
        }
    }

    let position = |p: P3| {
        let local = tilt_point(palp_point(p, pose), pose.roll, pose.pitch);
        P3::from_xy(
            body_map(V::new(local.x, local.y)),
            local.z * z + pose.elevation + pose.body_offset,
        )
    };
    if let Some(hair) = hair {
        world_setae.extend(
            hair.parts[0]
                .iter()
                .copied()
                .map(|guide| WorldSeta::from_guide(guide, &position, z, pose.species)),
        );
    }

    surf.instance(&model.parts[0], Material { part: 0, seed: 419 }, |v| {
        let p = position(v.p);
        let normal = tilt_vector(v.n, pose.roll, pose.pitch);
        let yaw = if v.p.x < -3.8 {
            pose.abdomen_yaw
        } else {
            pose.head_yaw
        };
        let n = V::new(normal.x, normal.y).rot(yaw);
        (p, P3::from_xy(n, normal.z))
    });
    brush_setae(&mut world_setae, pose.brush_touch, pose.brush_strength);
    world_setae.sort_unstable_by(|a, b| a.depth().total_cmp(&b.depth()));
    for fiber in world_setae {
        surf.seta(fiber);
    }
    Some(surf.resolve())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_model_parses_and_all_parts_are_nonempty() {
        for species in [Species::Wolf, Species::DarwinBark, Species::Jumping] {
            let data = model_bytes(species);
            let m = Model::load(data).expect("Bundled Blender export must be valid SDM1");
            for p in m.parts {
                assert!(!p.vertices.is_empty() && !p.triangles.is_empty());
            }
            assert!(Model::load(&data[..data.len().min(27)]).is_none());
            assert!(available(species));
        }
        assert_ne!(WOLF_BYTES, DARWIN_BYTES);
        assert_ne!(WOLF_BYTES, JUMPING_BYTES);
        assert_ne!(JUMPING_BYTES, DARWIN_BYTES);
    }
    #[test]
    fn depth_buffer_resolves_front_triangle_and_premultiplies() {
        let mut canvas = Surface::new(Species::DarwinBark);
        let v = |x, y, z, c| RasterVertex {
            xy: V::new(x, y),
            depth: z,
            normal: P3::new(0., 0., 1.),
            object: P3::default(),
            c,
        };
        let back = [255., 20., 10., 255.];
        let front = [10., 230., 90., 255.];
        canvas.triangle(
            v(0., 0., 1., back),
            v(12., 0., 1., back),
            v(0., 12., 1., back),
            Material { part: 0, seed: 1 },
        );
        canvas.triangle(
            v(0., 0., 4., front),
            v(12., 0., 4., front),
            v(0., 12., 4., front),
            Material { part: 0, seed: 1 },
        );
        canvas.triangle(
            v(0., 0., 2., back),
            v(12., 0., 2., back),
            v(0., 12., 2., back),
            Material { part: 0, seed: 1 },
        );
        let image = canvas.resolve();
        assert!(image[257] >> 24 == 255 && ((image[257] >> 8) & 255) > ((image[257] >> 16) & 255));
        assert_eq!(image[SIDE * SIDE - 1], 0);
        for p in image {
            for shift in [0, 8, 16] {
                assert!(((p >> shift) & 255) <= p >> 24);
            }
        }
    }

    #[test]
    fn anatomical_hinge_preserves_toe_and_continuity() {
        let root = P3::new(0., 0., 7.);
        for species in [Species::Wolf, Species::DarwinBark, Species::Jumping] {
            for index in 0..8 {
                let side = if index < 4 { -1. } else { 1. };
                let mut last: Option<P3> = None;
                for i in 0..40 {
                    let phase = i as f32 * 0.10;
                    let toe = P3::new(
                        12. + phase.sin() * 5.,
                        side * (24. + phase.cos() * 4.),
                        phase.sin().max(0.) * 3.,
                    );
                    let leg = solve_leg(LegIk {
                        species,
                        index,
                        root,
                        toe,
                        nominal: 30.,
                        heading: phase * 0.03,
                        gait: phase.sin().max(0.),
                        floor: 0.,
                        suspension: 0.,
                    });
                    assert!(leg.points.iter().all(|p| p.finite()));
                    assert!(leg.points[0].sub(root).dot(leg.points[0].sub(root)) < 1e-8);
                    assert!(leg.points[3].sub(toe).dot(leg.points[3].sub(toe)) < 1e-8);
                    assert!(leg.hinge_axis.dot(leg.hinge_axis) > 0.9);
                    if let Some(prev) = last {
                        let motion = leg.points[1].sub(prev);
                        assert!(motion.dot(motion) < 6.0, "abrupt joint movement");
                    }
                    last = Some(leg.points[1]);
                }
            }
        }
    }
    #[test]
    fn material_has_stable_fibers_and_smooth_lenses() {
        let s = Surface::new(Species::Jumping);
        let mat = Material { part: 0, seed: 419 };
        let normal = P3::new(0., 0., 1.);
        let p = P3::new(-9., 1., 12.);
        let c = [52., 46., 42., 255.];
        let first = s.shade(normal, p, c, mat);
        assert_eq!(first, s.shade(normal, p, c, mat));
        assert_ne!(
            first,
            s.shade(normal, p.add(P3::new(0.3, 0.8, 0.0)), c, mat)
        );
        assert!(eye_region(Species::Jumping, P3::new(16.8, 2.85, 13.67)));
        assert!(!eye_region(Species::Jumping, p));
    }

    #[test]
    fn setae_guides_are_complete_and_occluded_by_real_depth() {
        for (species, count) in [
            (Species::Wolf, 2690),
            (Species::DarwinBark, 2102),
            (Species::Jumping, 3278),
        ] {
            let bytes = setae_bytes(species);
            assert_eq!(SetaModel::load(bytes).unwrap().assembled_count(), count);
            assert!(SetaModel::load(&bytes[..22]).is_none());
        }
        let mut canvas = Surface::new(Species::DarwinBark);
        let hair = WorldSeta {
            root: P3::new(20., 20., 1.),
            tip: P3::new(22., 20., 2.),
            radius: 0.18,
            color: [190, 181, 166, 230],
        };
        canvas.depth.fill(1000.);
        canvas.seta(hair);
        assert!(canvas.pixels.iter().all(|&p| p == 0));
        canvas.depth.fill(f32::NEG_INFINITY);
        canvas.seta(hair);
        assert!(canvas.pixels.iter().any(|&p| p >> 24 > 0));
        for p in canvas.pixels {
            for shift in [0, 8, 16] {
                assert!(((p >> shift) & 255) <= p >> 24)
            }
        }
    }

    #[test]
    fn virtual_brush_bends_nearby_shafts_without_moving_roots() {
        let a = WorldSeta {
            root: P3::new(20., 21., 2.),
            tip: P3::new(21., 21., 3.),
            radius: 0.10,
            color: [110, 91, 73, 230],
        };
        let b = WorldSeta {
            root: P3::new(50., 50., 2.),
            tip: P3::new(51., 50., 3.),
            radius: 0.10,
            color: [110, 91, 73, 230],
        };
        let mut fibers = [a, b];
        brush_setae(&mut fibers, Some(projected(a.root) + V::new(-2., 0.)), 0.9);
        let change = fibers[0].tip.sub(a.tip);
        assert!(change.dot(change) > 0.0001);
        assert!(fibers[0].root.sub(a.root).dot(fibers[0].root.sub(a.root)) < 1e-8);
        let old = a.tip.sub(a.root);
        let new = fibers[0].tip.sub(fibers[0].root);
        assert!((old.dot(old) - new.dot(new)).abs() < 0.0001);
        assert!(fibers[1].tip.sub(b.tip).dot(fibers[1].tip.sub(b.tip)) < 1e-8);
        brush_setae(&mut fibers, None, 1.0);
    }
}

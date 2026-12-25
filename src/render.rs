//! Software renderer for the three distinct spiders. All geometry, hairs,
//! stripes and silks are synthesized here; there are no bundled bitmaps.
//! Native little-endian u32 = B,G,R,A bytes for a premultiplied Win32 DIB.
use crate::sim::{Gesture, HuntStage, PreyKind, Species, Spider, V};
#[path = "mesh3d.rs"]
mod mesh3d;
use std::f32::consts::{PI, TAU};

pub const SIZE: i32 = 256;
pub const WEB_SIZE: i32 = 384;
const MID: f32 = SIZE as f32 / 2.;
type Rgb = [f32; 3];

struct Canvas {
    side: i32,
    px: Vec<u32>,
}
impl Canvas {
    fn new() -> Self {
        Self::square(SIZE)
    }
    fn square(side: i32) -> Self {
        Self {
            side,
            px: vec![0; (side * side) as usize],
        }
    }
    #[inline]
    fn over(&mut self, x: i32, y: i32, c: Rgb, alpha: f32) {
        if !(0..self.side).contains(&x) || !(0..self.side).contains(&y) {
            return;
        }
        let a = (alpha.clamp(0., 1.) * 255. + 0.5) as u32;
        if a == 0 {
            return;
        }
        let p = &mut self.px[(y * self.side + x) as usize];
        let old = *p;
        let k = 255 - a;
        let blend = |channel: usize, shift: u32| -> u32 {
            (c[channel].clamp(0., 255.) as u32 * a + ((old >> shift) & 255) * k + 127) / 255
        };
        *p = (a + (((old >> 24) * k + 127) / 255)) << 24
            | blend(0, 16) << 16
            | blend(1, 8) << 8
            | blend(2, 0);
    }

    /// Composite the directly rasterized 3D triangles over the existing
    /// premultiplied silk/shadow buffer without multiplying alpha twice.
    fn mesh_layer(&mut self, layer: &[u32]) {
        if layer.len() != self.px.len() {
            return;
        }
        for (dst, &src) in self.px.iter_mut().zip(layer) {
            let sa = src >> 24;
            if sa == 0 {
                continue;
            }
            if sa == 255 {
                *dst = src;
                continue;
            }
            let inv = 255 - sa;
            let old = *dst;
            let blend = |shift: u32| -> u32 {
                ((src >> shift) & 255) + (((old >> shift) & 255) * inv + 127) / 255
            };
            *dst = blend(24) << 24 | blend(16) << 16 | blend(8) << 8 | blend(0);
        }
    }

    // Anti-aliased tapered capsule. Distances measured at pixel centres.
    fn stroke(&mut self, a: V, b: V, ra: f32, rb: f32, c: Rgb, opacity: f32) {
        let d = b - a;
        let d2 = (d.x * d.x + d.y * d.y).max(0.0001);
        let r = ra.max(rb) + 1.;
        let x0 = ((a.x.min(b.x) - r).floor() as i32).max(0);
        let x1 = ((a.x.max(b.x) + r).ceil() as i32).min(self.side - 1);
        let y0 = ((a.y.min(b.y) - r).floor() as i32).max(0);
        let y1 = ((a.y.max(b.y) + r).ceil() as i32).min(self.side - 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let q = V::new(x as f32 + 0.5 - a.x, y as f32 + 0.5 - a.y);
                let t = ((q.x * d.x + q.y * d.y) / d2).clamp(0., 1.);
                let rad = ra + (rb - ra) * t;
                let dd = q - d * t;
                let coverage = (rad + 0.5 - (dd.x * dd.x + dd.y * dd.y).sqrt()).clamp(0., 1.);
                self.over(x, y, c, coverage * opacity);
            }
        }
    }
    /// Shaded oblate ellipsoid. u,v are object-space; light remains anchored
    /// to screen upper left as the spider turns.
    fn ellipsoid(&mut self, p: V, angle: f32, rx: f32, ry: f32, ink: impl Fn(f32, f32) -> Rgb) {
        let (si, co) = angle.sin_cos();
        let m = rx.max(ry) + 1.;
        for y in ((p.y - m) as i32).max(0)..=((p.y + m).ceil() as i32).min(self.side - 1) {
            for x in ((p.x - m) as i32).max(0)..=((p.x + m).ceil() as i32).min(self.side - 1) {
                let dx = x as f32 + 0.5 - p.x;
                let dy = y as f32 + 0.5 - p.y;
                let u = (co * dx + si * dy) / rx;
                let v = (-si * dx + co * dy) / ry;
                let rr = u * u + v * v;
                let coverage = ((1. - rr.sqrt()) * rx.min(ry) + 0.5).clamp(0., 1.);
                if coverage == 0. {
                    continue;
                }
                let z = (1. - rr).max(0.).sqrt();
                let nx = co * u - si * v;
                let ny = si * u + co * v;
                let light = 0.57 + 0.53 * (-0.38 * nx - 0.49 * ny + 0.78 * z).max(0.);
                let sheen = 18. * (-0.33 * nx - 0.47 * ny + 0.819 * z).clamp(0., 1.).powi(16);
                let mut c = ink(u, v);
                for a in &mut c {
                    *a = *a * light + sheen
                }
                self.over(x, y, c, coverage);
            }
        }
    }
}
fn mix(a: Rgb, b: Rgb, w: f32) -> Rgb {
    let k = w.clamp(0., 1.);
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}
fn jitter(n: u32) -> f32 {
    let mut h = n.wrapping_mul(0x9e3779b9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h >> 13;
    (h >> 8) as f32 / 16_777_216.
}
fn offset(v: V, x: f32, y: f32) -> V {
    v + V::new(x, y)
}

impl Canvas {
    fn sculpted(
        &mut self,
        p: V,
        angle: f32,
        rx: f32,
        ry: f32,
        profile: impl Fn(f32, f32) -> f32,
        ink: impl Fn(f32, f32) -> Rgb,
    ) {
        let (si, co) = angle.sin_cos();
        let m = rx.max(ry) * 1.45 + 2.;
        for y in ((p.y - m) as i32).max(0)..=((p.y + m).ceil() as i32).min(self.side - 1) {
            for x in ((p.x - m) as i32).max(0)..=((p.x + m).ceil() as i32).min(self.side - 1) {
                let dx = x as f32 + 0.5 - p.x;
                let dy = y as f32 + 0.5 - p.y;
                let u = (co * dx + si * dy) / rx;
                let v = (-si * dx + co * dy) / ry;
                let rr = profile(u, v);
                let cov = ((1. - rr) * rx.min(ry) + 0.5).clamp(0., 1.);
                if cov <= 0. {
                    continue;
                }
                let nx = co * u - si * v;
                let ny = si * u + co * v;
                let z = (1. - rr * rr).max(0.).sqrt();
                let fold = grain(u, v, 7., 93);
                let light =
                    0.45 + 0.68 * (-0.36 * nx - 0.52 * ny + 0.84 * z).max(0.) + 0.18 * (fold - 0.5);
                let mut c = ink(u, v);
                for a in &mut c {
                    *a *= light;
                }
                self.over(x, y, c, cov);
            }
        }
    }
}
// Object-space, coherent texture: hash lattice interpolated to avoid obvious
// stripes or a crawling screen-space noise pattern as the animal turns.
fn grain(u: f32, v: f32, scale: f32, seed: u32) -> f32 {
    let x = u * scale + 73.1;
    let y = v * scale + 139.3;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let f = |s: f32| s * s * (3. - 2. * s);
    let tx = f(x.fract());
    let ty = f(y.fract());
    let h = |a: i32, b: i32| {
        jitter((a as u32).wrapping_mul(0x85ebca6b) ^ (b as u32).wrapping_mul(0xc2b2ae35) ^ seed)
    };
    let a = h(ix, iy) * (1. - tx) + h(ix + 1, iy) * tx;
    let b = h(ix, iy + 1) * (1. - tx) + h(ix + 1, iy + 1) * tx;
    a * (1. - ty) + b * ty
}
fn sc(species: Species) -> ([f32; 3], [f32; 3], [f32; 3], [f32; 4]) {
    match species {
        Species::Wolf => (
            [88., 60., 42.],
            [168., 138., 103.],
            [36., 30., 27.],
            [2.7, 2.2, 1.35, 0.36],
        ),
        Species::DarwinBark => (
            [76., 63., 53.],
            [172., 161., 139.],
            [34., 33., 33.],
            [2.3, 1.95, 1.2, 0.32],
        ),
        Species::Jumping => (
            [37., 36., 35.],
            [150., 135., 113.],
            [18., 19., 21.],
            [3.15, 2.8, 1.75, 0.60],
        ),
    }
}
// A single tapered swept surface with rounded anatomical turns. It is
// rasterized once per leg, so capsule end caps no longer give it Lego-like
// elbows, double-dark seams or flat sticks. The curve follows the IK joints,
// never moves the simulated toe, and retains object-space surface texture.
#[derive(Clone, Copy)]
struct TubePiece {
    a: V,
    d: V,
    n: V,
    l: f32,
    along: f32,
}
fn rounded_path(knots: [V; 4]) -> Vec<TubePiece> {
    let mut pts = vec![knots[0]];
    for j in 1..3 {
        let a = knots[j - 1];
        let b = knots[j];
        let c = knots[j + 1];
        let blend = if j == 1 { 0.18 } else { 0.24 };
        let p = b.lerp(a, blend);
        let q = b.lerp(c, blend);
        pts.push(p);
        for k in 1..=5 {
            let t = k as f32 / 5.;
            pts.push(p.lerp(b, t).lerp(b.lerp(q, t), t));
        }
    }
    pts.push(knots[3]);
    let mut dist = 0.;
    let mut out = Vec::with_capacity(pts.len());
    for pair in pts.windows(2) {
        let ab = pair[1] - pair[0];
        let l = ab.len();
        if l < 0.001 {
            continue;
        }
        let d = ab / l;
        out.push(TubePiece {
            a: pair[0],
            d,
            n: V::new(-d.y, d.x),
            l,
            along: dist,
        });
        dist += l;
    }
    out
}
fn tube_radius(s: f32) -> f32 {
    // Femur bulges gently; narrow flexible patella joint followed by tibia,
    // metatarsus and tapering tarsus. All radii are continuous.
    let keys = [
        (0., 0.73),
        (0.10, 0.98),
        (0.22, 0.94),
        (0.39, 0.75),
        (0.46, 0.60),
        (0.53, 0.66),
        (0.63, 0.64),
        (0.76, 0.43),
        (0.84, 0.30),
        (0.94, 0.17),
        (1., 0.085),
    ];
    for p in keys.windows(2) {
        if s <= p[1].0 {
            let t = ((s - p[0].0) / (p[1].0 - p[0].0)).clamp(0., 1.);
            let smooth = t * t * (3. - 2. * t);
            return p[0].1 + (p[1].1 - p[0].1) * smooth;
        }
    }
    0.085
}
fn limb(c: &mut Canvas, knots: [V; 4], z: f32, idx: usize, species: Species) {
    let (base, pale, dark, widths) = sc(species);
    let pieces = rounded_path(knots);
    let Some(last) = pieces.last() else {
        return;
    };
    let len = (last.along + last.l).max(0.01);
    let couple = idx % 4;
    let bulk = match species {
        Species::Wolf => 0.94 - [0.02, 0.07, 0.09, 0.03][couple],
        Species::DarwinBark => 0.86 - [0., 0.02, 0.12, 0.03][couple],
        Species::Jumping => [1.03, 0.83, 0.76, 0.89][couple],
    };
    let width = widths[0] * bulk * z;
    let r = width + 1.;
    let x0 = ((knots.iter().map(|p| p.x).fold(f32::MAX, f32::min) - r).floor() as i32).max(0);
    let x1 =
        ((knots.iter().map(|p| p.x).fold(f32::MIN, f32::max) + r).ceil() as i32).min(c.side - 1);
    let y0 = ((knots.iter().map(|p| p.y).fold(f32::MAX, f32::min) - r).floor() as i32).max(0);
    let y1 =
        ((knots.iter().map(|p| p.y).fold(f32::MIN, f32::max) + r).ceil() as i32).min(c.side - 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let p = V::new(x as f32 + 0.5, y as f32 + 0.5);
            let mut best = f32::MAX;
            let mut s = 0.;
            let mut norm = V::default();
            let mut across = 0.;
            for seg in &pieces {
                let q = p - seg.a;
                let t = (q.x * seg.d.x + q.y * seg.d.y).clamp(0., seg.l);
                let k = (seg.along + t) / len;
                let dd = q - seg.d * t;
                let dsq = dd.x * dd.x + dd.y * dd.y;
                // Find nearest centerline first; expensive profile calculated once.
                if dsq < best {
                    best = dsq;
                    s = k;
                    norm = seg.n;
                    across = dd.x * seg.n.x + dd.y * seg.n.y;
                }
            }
            let rad = width * tube_radius(s);
            let cov = (rad + 0.5 - best.sqrt()).clamp(0., 1.);
            if cov <= 0. {
                continue;
            }
            let v = (across / rad.max(0.04)).clamp(-1., 1.);
            let zz = (1. - v * v).max(0.).sqrt();
            let incidence = (zz * 0.82 - v * (norm.x * 0.33 + norm.y * 0.49)).max(0.);
            let lum = 0.46 + 0.70 * incidence;
            let n = grain(s, v, 10., (idx * 81) as u32 + 9);
            let fine = grain(s, v, 34., (idx * 61) as u32 + 419);
            let mottled = grain(s, v, 4., (idx * 47) as u32 + 313);
            let ann = (0.5 + 0.5 * (s * 38. + v * 0.52 + idx as f32 * 0.2 + mottled * 0.78).cos())
                .powi(9);
            let col = match species {
                Species::Wolf => mix(base, pale, 0.20 + 0.27 * n + 0.12 * fine),
                Species::DarwinBark => mix(base, pale, (n - 0.31) * 1.14 + 0.25 * mottled),
                Species::Jumping => mix(base, pale, 0.07 + 0.09 * fine + ann * 0.25),
            };
            let mut col = mix(
                col,
                dark,
                ann * if species == Species::Jumping {
                    0.31
                } else {
                    0.60
                },
            );
            let gloss = if species == Species::Jumping { 5. } else { 18. };
            let spec = gloss
                * (zz * 0.86 - v * (norm.x * 0.35 + norm.y * 0.44))
                    .clamp(0., 1.)
                    .powi(20);
            for p in &mut col {
                *p = *p * lum + spec;
            }
            c.over(x, y, col, cov);
        }
    }
    // Real segmented setae, aligned with the local tangent to the continuous
    // surface. Fine fibers accumulate into a fuzzy perimeter on salticids.
    let count = match species {
        Species::Wolf => 32,
        Species::DarwinBark => 28,
        Species::Jumping => 49,
    };
    for j in 0..count {
        let seed = (idx * 311 + j * 79) as u32;
        let t = 0.025 + 0.93 * ((j as f32 + jitter(seed + 31)) / count as f32);
        let distance = t * len;
        let seg = pieces
            .iter()
            .find(|p| distance <= p.along + p.l)
            .unwrap_or(last);
        let side = if j % 2 == 0 { 1. } else { -1. };
        let r = width * tube_radius(t);
        let along = (distance - seg.along).clamp(0., seg.l);
        let root = seg.a + seg.d * along + seg.n * (r * side * 0.74);
        let hair = (0.4 + 1.3 * jitter(seed + 123))
            * z
            * (1. - t * 0.39)
            * if species == Species::Jumping {
                1.31
            } else {
                1.
            };
        let tip = root + (seg.n * (side * 0.74) + seg.d * 0.70) * hair;
        c.stroke(
            root,
            tip,
            0.17 * z,
            0.015 * z,
            mix(base, pale, 0.26 + jitter(seed + 93) * 0.55),
            0.72,
        );
    }
    // Two short terminal claws at the end of the supporting tarsus.
    for side in [-1., 1.] {
        let p = knots[3] - last.d * (0.45 * z) + last.n * (side * 0.18 * z);
        c.stroke(
            p,
            p + last.d * (0.60 * z) + last.n * (side * 0.16 * z),
            0.18 * z,
            0.045 * z,
            dark,
            0.95,
        );
    }
}

fn bark_profile(u: f32, v: f32) -> f32 {
    // Flattened, scalloped, broadly triangular adult female orbweaver abdomen.
    // Posterior broad shoulders gradually taper into the pedicel at front.
    let scale = (1.05 - 0.27 * u).clamp(0.70, 1.4);
    let w = (v / scale).abs();
    let n = grain(u, v, 3.5, 21);
    (u * u + w * w).sqrt() + 0.062 * ((u * 10.5 + v.abs() * 5.).cos()) + 0.045 * (n - 0.5)
}

fn abdomen_color(species: Species, u: f32, v: f32) -> Rgb {
    let fine = grain(u, v, 19., 71);
    let broad = grain(u, v, 4.8, 31);
    match species {
        Species::Wolf => {
            let base = mix(
                [52., 38., 30.],
                [157., 121., 82.],
                0.28 + 0.45 * fine + 0.15 * broad,
            );
            let edge = ((v.abs() - (0.32 + 0.13 * (u * 3.7 + 0.6).cos())) / 0.15).abs();
            let leaf = (1. - edge).max(0.);
            let chevron = (0.5 + 0.5 * (u * 19. + v.abs() * 7. + broad * 0.8).cos()).powi(6);
            let flank = (1. - ((v.abs() - 0.76) / 0.24).abs()).max(0.);
            let blaze = (1. - (v / 0.115).abs()).max(0.) * (1. - u.abs()).max(0.);
            mix(
                mix(
                    mix(base, [38., 30., 28.], 0.62 * leaf),
                    [205., 174., 125.],
                    0.65 * chevron * (1. - v.abs()).max(0.) + 0.34 * flank,
                ),
                [184., 150., 106.],
                0.76 * blaze,
            )
        }
        Species::DarwinBark => {
            let m = 0.68 * broad + 0.32 * grain(u, v, 9., 89);
            let dark = mix([15., 16., 17.], [61., 57., 52.], fine);
            let bark = mix([51., 47., 44.], [131., 116., 101.], fine);
            let lichen = mix([138., 132., 118.], [205., 197., 180.], fine);
            let blotch = mix(dark, bark, ((m - 0.29) * 4.).clamp(0., 1.));
            let relief = ((m - 0.51) * 8.).clamp(0., 1.);
            let vein = (0.5 + 0.5 * (u * 26. + v.abs() * 13. + broad * 12.).cos()).powi(7);
            mix(mix(blotch, lichen, relief), [45., 42., 39.], 0.55 * vein)
        }
        Species::Jumping => {
            let base = mix([17., 18., 20.], [65., 58., 49.], fine * 0.50 + broad * 0.28);
            // Phidippus audax-inspired triad: a central irregular diamond and two
            // separate rear pale flecks; not painted cartoon eyes.
            let centre = ((u - 0.23).abs() / 0.27 + (v.abs() / 0.35)).clamp(0., 2.);
            let rear = ((u + 0.56).powi(2) / 0.17_f32.powi(2)
                + (v.abs() - 0.43).powi(2) / 0.17_f32.powi(2))
            .sqrt();
            let mark = ((1.07 - centre) * 4.)
                .max(((1.05 - rear) * 4.).max(0.))
                .clamp(0., 1.);
            mix(
                base,
                mix([137., 121., 97.], [246., 236., 212.], fine),
                mark * (0.76 + 0.24 * broad),
            )
        }
    }
}

fn body_hairs(
    c: &mut Canvas,
    map: &impl Fn(V) -> V,
    center: V,
    radii: (f32, f32),
    z: f32,
    species: Species,
    abdomen: bool,
) {
    let (rx, ry) = radii;
    let (base, pale, _, _) = sc(species);
    let count = if species == Species::Jumping {
        210
    } else if species == Species::Wolf {
        105
    } else {
        70
    };
    // Radial edge fibers plus short, swept surface setae. Colors follow
    // underlying pattern so marking edges look like patches of actual hairs.
    for i in 0..count as u32 {
        let a = (i as f32 + jitter(i + 203) * 0.84) * TAU / count as f32;
        let (sn, cs) = a.sin_cos();
        let ring = if i % 3 == 0 {
            0.90 + 0.06 * jitter(i + 911)
        } else {
            0.48 + 0.44 * jitter(i + 911)
        };
        let (u, v) = (cs * ring, sn * ring);
        let scale = if species == Species::DarwinBark && abdomen {
            (1.05 - 0.27 * u).clamp(0.70, 1.4)
        } else {
            1.
        };
        let at = center + V::new(rx * u, ry * v * scale);
        let dir = V::new(cs * 0.62 - 0.66, sn).norm();
        let len = (0.55 + 1.6 * jitter(i + 113))
            * if species == Species::Jumping {
                1.13
            } else {
                0.80
            };
        let shade = if abdomen {
            abdomen_color(species, u, v)
        } else {
            mix(base, pale, jitter(i + 373) * 0.7)
        };
        let light = if i % 4 == 0 { 0.48 } else { 0.10 };
        c.stroke(
            map(at),
            map(at + dir * len),
            0.22 * z,
            0.02 * z,
            mix(shade, pale, light),
            if i % 3 == 0 { 0.76 } else { 0.57 },
        );
    }
}
fn eye(c: &mut Canvas, p: V, r: f32, blue: f32) {
    c.ellipsoid(p, 0., r, r, |u, v| {
        let iris = (1. - ((u * u + v * v).sqrt() - 0.80).abs() * 7.).max(0.);
        mix([5., 8., 10.], [21. + blue, 38. + blue, 42. + blue], iris)
    });
    c.stroke(
        offset(p, -r * 0.29, -r * 0.35),
        offset(p, -r * 0.13, -r * 0.28),
        r * 0.23,
        r * 0.12,
        [211., 228., 229.],
        0.92,
    );
}

/// Clip a silk segment to the DIB. Keeping world endpoints immutable is
/// important: a thread is never shortened or moved in the simulation.
fn clip_silk(a: V, b: V, side: i32) -> Option<(V, V)> {
    let d = b - a;
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    for (p, q) in [
        (-d.x, a.x),
        (d.x, side as f32 - 1. - a.x),
        (-d.y, a.y),
        (d.y, side as f32 - 1. - a.y),
    ] {
        if p.abs() < 0.00001 {
            if q < 0. {
                return None;
            }
            continue;
        }
        let t = q / p;
        if p < 0. {
            lo = lo.max(t);
        } else {
            hi = hi.min(t);
        }
        if lo > hi {
            return None;
        }
    }
    Some((a + d * lo, b.lerp(a, 1. - hi)))
}
fn silk(c: &mut Canvas, a: V, b: V, tension: f32, opacity: f32) {
    let Some((a, b)) = clip_silk(a, b, c.side) else {
        return;
    };
    let taut = tension.clamp(0., 1.);
    let r = 0.36 + 0.15 * taut;
    // Diffuse cool shadow and a narrow translucent filament. Width and
    // glint respond to the constraint load, not an elapsed animation.
    c.stroke(
        offset(a, 0.58, 0.76),
        offset(b, 0.58, 0.76),
        r + 0.17,
        r + 0.17,
        [30., 35., 40.],
        0.35 * opacity,
    );
    c.stroke(
        a,
        b,
        r,
        r,
        mix([179., 190., 191.], [222., 234., 230.], taut),
        opacity * (0.65 + 0.26 * taut),
    );
}
fn translucent_oval(c: &mut Canvas, p: V, rx: f32, ry: f32, angle: f32, color: Rgb, opacity: f32) {
    let (si, co) = angle.sin_cos();
    let m = rx.max(ry) + 1.;
    for y in ((p.y - m).floor() as i32).max(0)..=((p.y + m).ceil() as i32).min(c.side - 1) {
        for x in ((p.x - m).floor() as i32).max(0)..=((p.x + m).ceil() as i32).min(c.side - 1) {
            let dx = x as f32 + 0.5 - p.x;
            let dy = y as f32 + 0.5 - p.y;
            let u = (co * dx + si * dy) / rx;
            let v = (-si * dx + co * dy) / ry;
            let rr = (u * u + v * v).sqrt();
            let cov = ((1. - rr) * rx.min(ry) + 0.5).clamp(0., 1.);
            if cov > 0. {
                c.over(x, y, color, cov * opacity * (0.40 + 0.60 * rr.min(1.)));
            }
        }
    }
}
/// Render-local shape of prey; its position and heading are always owned
/// by the simulator. Wingbeats/leg flex do not alter the click target or
/// move the host cursor.
struct PreyVisual {
    angle: f32,
    scale: f32,
    movement: f32,
    struggle: f32,
    time: f32,
    trapped: bool,
    wrap: f32,
}
impl PreyVisual {
    fn local(&self, p: V) -> V {
        V::new(MID, MID) + p.rot(self.angle) * self.scale
    }
}
fn beetle(c: &mut Canvas, v: &PreyVisual) {
    let z = v.scale;
    let a = v.angle;
    let map = |p: V| v.local(p);
    // Ground beetle: two hard elytra, small pronotum and head, six
    // articulated legs. The virtual crawler leaves no fake action symbols.
    c.stroke(
        offset(map(V::new(-3., 0.)), 1.4, 1.7),
        offset(map(V::new(4., 0.)), 1.4, 1.7),
        3.0 * z,
        2.1 * z,
        [10., 13., 16.],
        0.28,
    );
    for sign in [-1., 1.] {
        for j in 0..3 {
            let joint = [3.2, 0.7, -2.5][j];
            let step = (v.time * 16. + j as f32 * PI + sign * 1.2).sin() * v.movement;
            let curl = if v.trapped {
                0.58 + 0.20 * v.struggle
            } else {
                1.
            };
            let p = V::new(joint, sign * 1.6);
            let knee = V::new(
                joint + [2.4, 0., -2.6][j] + step * 0.9,
                sign * (3.9 + step * 0.6) * curl,
            );
            let end = V::new(
                joint + [3.6, -0.9, -4.0][j] + step * 1.5,
                sign * (5.4 + step * 0.8) * curl,
            );
            c.stroke(map(p), map(knee), 0.48 * z, 0.36 * z, [55., 37., 27.], 0.98);
            c.stroke(
                map(knee),
                map(end),
                0.31 * z,
                0.075 * z,
                [110., 77., 45.],
                0.88,
            );
        }
    }
    for sign in [-1., 1.] {
        let p = map(V::new(-2.3, sign * 1.36));
        c.ellipsoid(p, a, 4.7 * z, 1.75 * z, |u, w| {
            let carved = (0.5 + 0.5 * (w * 25.).cos()).powi(5);
            let pigment = grain(u, w, 12., 31 + if sign < 0. { 7 } else { 19 });
            mix(
                [35., 28., 22.],
                [148., 111., 70.],
                0.24 + 0.22 * carved + 0.16 * pigment,
            )
        });
    }
    c.stroke(
        map(V::new(-6.5, 0.)),
        map(V::new(1.2, 0.)),
        0.18 * z,
        0.17 * z,
        [27., 22., 21.],
        0.9,
    );
    c.ellipsoid(map(V::new(2., 0.)), a, 2.45 * z, 2.7 * z, |u, w| {
        mix(
            [43., 30., 26.],
            [124., 84., 49.],
            0.35 + 0.27 * grain(u, w, 8., 301),
        )
    });
    c.ellipsoid(map(V::new(4.7, 0.)), a, 1.65 * z, 1.85 * z, |u, w| {
        mix(
            [31., 25., 24.],
            [101., 79., 51.],
            0.31 + 0.3 * grain(u, w, 11., 104),
        )
    });
    for sign in [-1., 1.] {
        let eye = map(V::new(5.2, sign * 1.1));
        c.ellipsoid(eye, a, 0.65 * z, 0.53 * z, |_, _| [14., 16., 19.]);
        let wav = (v.time * 7.5 + sign * 2.1).sin() * (v.movement + v.struggle) * 0.9;
        c.stroke(
            map(V::new(5.4, sign * 0.7)),
            map(V::new(7.2, sign * (2.1 + wav))),
            0.22 * z,
            0.15 * z,
            [99., 77., 49.],
            0.90,
        );
        c.stroke(
            map(V::new(7.2, sign * (2.1 + wav))),
            map(V::new(8.4, sign * (3.1 + wav * 1.2))),
            0.15 * z,
            0.035 * z,
            [132., 103., 69.],
            0.85,
        );
    }
}
fn fly(c: &mut Canvas, v: &PreyVisual) {
    let z = v.scale;
    let a = v.angle;
    let map = |p: V| v.local(p);
    // A fly's wings are too fast to resolve individual real wingbeats at
    // desktop frame rates: two faint translucent positions convey a blur
    // without a harsh screen strobe. Legs fold when caught.
    let flutter = if v.trapped {
        v.struggle * 0.65
    } else {
        0.35 + v.movement * 0.65
    };
    let phase = 0.5 + 0.5 * (v.time * TAU * 18.).sin();
    c.stroke(
        offset(map(V::new(-3., 0.)), 1.5, 2.2),
        offset(map(V::new(4., 0.)), 1.5, 2.2),
        2.5 * z,
        1.7 * z,
        [11., 14., 16.],
        0.25 * (1. - v.movement * 0.42),
    );
    for sign in [-1., 1.] {
        for j in 0..3 {
            let x = [3.3, 1.3, -0.8][j];
            let flex =
                (v.time * 12. + j as f32 * 2. + sign).sin() * 0.51 * (v.movement + v.struggle);
            let tuck = if v.trapped {
                0.66 + 0.24 * v.struggle
            } else {
                1. - v.movement * 0.28
            };
            c.stroke(
                map(V::new(x, sign * 1.25)),
                map(V::new(x + [2., 0., -1.5][j], sign * (3.5 + flex) * tuck)),
                0.34 * z,
                0.23 * z,
                [49., 42., 38.],
                0.98,
            );
            c.stroke(
                map(V::new(x + [2., 0., -1.5][j], sign * (3.5 + flex) * tuck)),
                map(V::new(
                    x + [3., -0.7, -3.][j],
                    sign * (4.6 + flex * 0.5) * tuck,
                )),
                0.25 * z,
                0.065 * z,
                [72., 61., 48.],
                0.9,
            );
        }
        let wing_open = (0.23 + flutter * (0.62 + phase * 0.15)) * (1. - v.wrap * 0.70);
        let wing_pos = V::new(-2.2, sign * (1.2 + 2.3 * wing_open));
        let wing_angle = a + sign * (-0.25 - wing_open * 0.69);
        translucent_oval(
            c,
            map(wing_pos),
            5.0 * z,
            (0.82 + 1.08 * wing_open) * z,
            wing_angle,
            [168., 188., 195.],
            0.46,
        );
        if flutter > 0.10 {
            translucent_oval(
                c,
                map(wing_pos + V::new(0., sign * 0.66)),
                4.9 * z,
                (0.65 + 1.25 * wing_open) * z,
                wing_angle + sign * 0.37,
                [184., 207., 210.],
                0.22 * flutter,
            );
        }
        let root = map(V::new(0.9, sign * 1.1));
        let outer = map(wing_pos + V::new(-3.8, sign * 1.25 * wing_open));
        c.stroke(root, outer, 0.23 * z, 0.08 * z, [140., 160., 170.], 0.52);
        c.stroke(
            root,
            outer + V::new(0.4, 0.5),
            0.11 * z,
            0.045 * z,
            [223., 228., 223.],
            0.25,
        );
    }
    c.ellipsoid(map(V::new(-3.0, 0.)), a, 4.3 * z, 2.15 * z, |u, w| {
        let stripes = (0.5 + 0.5 * (u * 18. + w * w * 3.).cos()).powi(5);
        mix(
            [35., 45., 43.],
            [120., 137., 120.],
            0.17 + 0.27 * grain(u, w, 9., 401) + 0.27 * stripes,
        )
    });
    c.ellipsoid(map(V::new(1.3, 0.)), a, 2.8 * z, 2.5 * z, |u, w| {
        mix(
            [28., 36., 37.],
            [96., 110., 99.],
            0.38 + 0.20 * grain(u, w, 11., 79),
        )
    });
    c.ellipsoid(map(V::new(4., 0.)), a, 1.82 * z, 2.17 * z, |u, w| {
        mix(
            [23., 25., 28.],
            [100., 47., 29.],
            0.4 + 0.3 * grain(u, w, 7., 22),
        )
    });
    for sign in [-1., 1.] {
        let eye = map(V::new(4.6, sign * 1.16));
        c.ellipsoid(eye, a, 1.04 * z, 0.90 * z, |u, w| {
            mix(
                [52., 20., 16.],
                [156., 66., 39.],
                0.24 + 0.34 * grain(u, w, 11., 91),
            )
        });
        c.stroke(
            map(V::new(5.3, sign * 0.82)),
            map(V::new(6.3, sign * 1.31)),
            0.19 * z,
            0.045 * z,
            [58., 48., 39.],
            0.9,
        );
    }
}
fn silk_wrapping(c: &mut Canvas, v: &PreyVisual) {
    if v.wrap <= 0. {
        return;
    }
    let z = v.scale;
    let map = |p: V| v.local(p);
    // Increasing actual wrapping progress lays crossed compressed bands
    // around prey, no gore. The insect's original body remains visible
    // through the initially translucent cocoon.
    let w = v.wrap.clamp(0., 1.);
    translucent_oval(
        c,
        map(V::new(-0.3, 0.)),
        6.4 * z,
        3.4 * z,
        v.angle,
        [224., 221., 205.],
        0.42 * w * w,
    );
    for i in 0..26u32 {
        let fraction = (w * 26. - i as f32).clamp(0., 1.);
        if fraction <= 0. {
            continue;
        }
        let along = -5.4 + 10.8 * jitter(i + 581);
        let lean = (jitter(i + 119) - 0.5) * 2.2;
        let thickness = (1. - (along / 6.6).powi(2)).max(0.).sqrt() * 3.18;
        let start = V::new(along - lean, -thickness);
        let end = V::new(along + lean, thickness);
        let mid = V::new(along + 0.8, 0.);
        let curve = |t: f32| start.lerp(mid, t).lerp(mid.lerp(end, t), t);
        let mut p = map(curve(0.));
        for j in 1..=4 {
            let q = map(curve(j as f32 / 4. * fraction));
            c.stroke(p, q, 0.26 * z, 0.23 * z, [224., 226., 211.], 0.69);
            p = q;
        }
    }
}
/// The prey layer is centered at the simulated prey world position by the
/// host. Hunt stage changes behavior/pose only (not its authoritative pos).
pub fn food(s: &Spider) -> Vec<u32> {
    let mut c = Canvas::new();
    let Some(f) = s.food.as_ref() else {
        return c.px;
    };
    if !f.visible || f.phase >= 1. {
        return c.px;
    }
    let age = f.stage_age.max(0.);
    let wrap = f.wrap_progress.clamp(0., 1.);
    let trapped = matches!(
        f.stage,
        HuntStage::Snared
            | HuntStage::Secure
            | HuntStage::Wrap
            | HuntStage::Carry
            | HuntStage::Feed
    );
    let struggle = match f.stage {
        HuntStage::Snared => 0.82 + 0.15 * (age * 6.7).sin(),
        HuntStage::Wrap => ((1. - wrap).powi(2) * 0.65).clamp(0., 0.65),
        HuntStage::Secure => 0.26 * (-age * 5.).exp(),
        _ => 0.,
    };
    let movement = if trapped {
        0.
    } else {
        (f.velocity.len() / 36.).clamp(0., 1.)
    };
    let v = PreyVisual {
        angle: if f.heading.is_finite() {
            f.heading
        } else {
            s.heading
        },
        scale: (1. - 0.76 * f.phase.clamp(0., 1.)).max(0.24),
        movement,
        struggle,
        time: s.elapsed,
        trapped,
        wrap,
    };
    match f.kind {
        PreyKind::Beetle => beetle(&mut c, &v),
        PreyKind::Fly => fly(&mut c, &v),
    };
    silk_wrapping(&mut c, &v);
    c.px
}

// Real web silk remains much finer than the spider's own body. The physics
// supplies endpoints, load and construction family. Fine capture spirals
// have a lower-width, softer translucent sheen than the supporting frame.
// No extra lines/rings are fabricated; broken segments are absent upstream.
fn web_silk(c: &mut Canvas, a: V, b: V, stress: f32, capture: bool) {
    let d = b - a;
    let len = d.len();
    if len < 0.01 {
        return;
    }
    let taut = stress.clamp(0., 1.);
    let dir = d / len;
    let shine = (dir.x * 0.43 + dir.y * 0.90).abs();
    let r = if capture {
        0.21 + 0.10 * taut
    } else {
        0.39 + 0.12 * taut
    };
    let alpha = if capture {
        0.54 + 0.14 * shine + 0.16 * taut
    } else {
        0.73 + 0.10 * shine + 0.12 * taut
    };
    let tint = mix(
        [161., 174., 177.],
        [227., 234., 226.],
        0.29 + shine * 0.40 + taut * 0.30,
    );
    // Solver segments already carry actual halfway-node sag. Render exactly
    // those two halves, without a fabricated catenary or extra path.
    if let Some((p, q)) = clip_silk(a, b, c.side) {
        c.stroke(
            offset(p, 0.45, 0.60),
            offset(q, 0.45, 0.60),
            r + 0.10,
            r + 0.10,
            [34., 40., 44.],
            if capture { 0.26 } else { 0.35 },
        );
        c.stroke(p, q, r, r, tint, alpha);
    }
}

/// Draw only the active connected edges of the actual corner-web solver,
/// centered on the web layer rather than the behavior hub.
pub fn physical_web(s: &Spider) -> Vec<u32> {
    let mut c = Canvas::square(WEB_SIZE);
    let mid = V::new(WEB_SIZE as f32 / 2., WEB_SIZE as f32 / 2.);
    let center = s.threads.surface_center();
    let map = |world: V| mid + (world - center);
    // Fine capture lines first, structural threads on top; all are bound
    // to the actual wall/edge anchors and move with the solver.
    for fine in [true, false] {
        for (a, b, tension, capture) in s.threads.web_lines().filter(|v| v.3 == fine) {
            web_silk(&mut c, map(a), map(b), tension, capture);
        }
    }
    c.px
}

// The playful visual strand is a separate render-only filament. Its far end
// is fixed on the requested visual target; no OS pointer is modified here.
fn play_silk(c: &mut Canvas, spinner: V, target: V, pulse: f32, velocity: f32) {
    let delta = target - spinner;
    let len = delta.len();
    if len < 0.5 {
        return;
    }
    let taut = (0.22 + len / 128. + velocity / 180.).clamp(0., 1.);
    let slack = (1. - taut) * len.min(90.) * 0.17;
    let dir = delta / len;
    let normal = V::new(-dir.y, dir.x);
    let control = spinner.lerp(target, 0.5) + V::new(0., slack) + normal * (pulse * slack * 0.32);
    let mut a = spinner;
    for i in 1..=16 {
        let t = i as f32 / 16.;
        let b = spinner.lerp(control, t).lerp(control.lerp(target, t), t);
        silk(c, a, b, taut, 0.95);
        a = b;
    }
}

pub fn model_available(species: Species) -> bool {
    mesh3d::available(species)
}
pub fn spider(s: &Spider) -> Vec<u32> {
    spider_impl(s, true)
}
#[cfg(test)]
pub fn spider_without_setae(s: &Spider) -> Vec<u32> {
    spider_impl(s, false)
}
#[cfg(test)]
pub fn physical_setae_count(species: Species) -> usize {
    mesh3d::physical_setae_count(species)
}
fn spider_impl(s: &Spider, include_setae: bool) -> Vec<u32> {
    let mut c = Canvas::new();
    let z = s.size;
    let species = s.species;
    let mid = V::new(MID, MID);
    let lift = s.lift.clamp(0., 1.);
    let map = |q: V| mid + q.rot(s.heading) * z;
    let crouch = s.crouch.clamp(0., 1.);
    let speed = (s.velocity.len() / (52. * z)).clamp(0., 1.);
    let weight = s
        .legs
        .iter()
        .enumerate()
        .map(|(i, leg)| (leg.progress * PI).sin().max(0.) * if i < 4 { -1. } else { 1. })
        .sum::<f32>();
    // Continuous load transfer bends the pedicel a few degrees, not the
    // whole animal. The two body segments counter-sway as feet support them.
    let knot = (s.attaching.clamp(0., 1.) * PI).sin();
    let sway = V::new(-0.24 * speed, -0.11 * weight + s.body_sway * 0.65);
    let side_speed = (s.velocity.rot(-s.heading).y / (52. * z)).clamp(-1., 1.);
    let head_angle = (0.027 * side_speed - 0.013 * weight + 0.012 * s.body_sway).clamp(-0.07, 0.07);
    let abd_angle = (-head_angle * 1.35 + 0.025 * speed * (s.gait * 0.55).sin() + 0.032 * knot)
        .clamp(-0.11, 0.11);
    let waist = V::new(-3.8, 0.);
    let body = |q: V| {
        let a = if q.x < waist.x { abd_angle } else { head_angle };
        let local = waist + (q - waist).rot(a);
        map(V::new(
            local.x * (1. - 0.07 * crouch),
            local.y * (1. + 0.08 * crouch),
        ) + sway)
            + V::new(0., -(lift * 8. + 0.35 * speed - crouch * 0.74) * z)
    };

    let (center, rx, ry, thorax, tx, ty) = match species {
        Species::Wolf => (V::new(-11.2, 0.), 15.5, 10.1, V::new(8., 0.), 10.7, 8.2),
        Species::DarwinBark => (V::new(-12.0, 0.), 17.4, 15.4, V::new(7.3, 0.), 8.7, 6.7),
        Species::Jumping => (V::new(-9.9, 0.), 11.6, 9.5, V::new(6.4, 0.), 10.35, 10.3),
    };

    let use_mesh = model_available(species);
    // Local coxa roots and spinnerets match each corresponding Blender rig.
    // Dimensions are pixel units before the user's overall pet scale.
    let (roots_x, roots_y, roots_z, spinner_pos, step_h) = match species {
        Species::Wolf => (
            [12.0, 7.7, 3.0, -1.0],
            [5.4, 7.2, 7.6, 6.0],
            [6.9, 7.2, 7.2, 6.8],
            [-25.3, 5.8],
            4.2,
        ),
        Species::DarwinBark => (
            [9.8, 7.0, 3.6, 0.5],
            [4.6, 5.5, 5.6, 4.1],
            [7.2, 7.2, 7.1, 7.0],
            [-27.2, 6.0],
            4.6,
        ),
        Species::Jumping => (
            [11.6, 7.8, 3.4, -0.8],
            [6.3, 8.4, 8.7, 6.8],
            [8.0, 8.0, 7.8, 7.4],
            [-20.3, 5.4],
            4.0,
        ),
    };

    let roll = s.body_roll();
    let pitch = s.body_pitch();
    let elevation =
        lift * match species {
            Species::Wolf => 19.8,
            Species::DarwinBark => 20.8,
            Species::Jumping => 24.0,
        } * z;
    let body_offset = -1.65 * crouch * z;
    let shadow_ground = (1. - (lift / 0.32).clamp(0., 1.)).powi(2);
    // The 3D path uses elevation in the projection instead of translating
    // the raster silhouette upward. Grounded feet remain exact anchors.
    let body3 = |q: V| body(q) + V::new(0., lift * 8. * z);
    let point3 = |q: V, height: f32| {
        let p = mesh3d::tilt_point(mesh3d::P3::from_xy(q, height), roll, pitch);
        mesh3d::P3::from_xy(body3(V::new(p.x, p.y)), p.z * z + elevation + body_offset)
    };
    let spinner = if use_mesh {
        mesh3d::projected(point3(V::new(spinner_pos[0], 0.), spinner_pos[1]))
    } else {
        body(center + V::new(-rx * 0.97, 0.))
    };

    let world = |p: V| mid + (p - s.pos);
    if let Some(anchor) = s.tether.or_else(|| s.active_thread().map(|(a, _)| a)) {
        silk(
            &mut c,
            world(anchor),
            spinner,
            if s.tether.is_some() {
                s.tether_tension.clamp(0., 1.)
            } else {
                0.52
            },
            0.96,
        );
    }
    // During actual Darwin wrapping the visible strand joins the live
    // spinneret to the prey's current physical position. Carrying moves the
    // finished silk bundle without indefinitely creating silk.
    if species == Species::DarwinBark {
        if let Some(f) = s
            .food
            .as_ref()
            .filter(|f| f.visible && matches!(f.stage, HuntStage::Wrap))
        {
            silk(
                &mut c,
                spinner,
                world(f.pos),
                0.58 + 0.26 * f.wrap_progress.clamp(0., 1.),
                0.80,
            );
        }
    }

    if let Some(endpoint) = s.play_line {
        play_silk(
            &mut c,
            spinner,
            world(endpoint),
            (s.elapsed * 8.).sin(),
            s.velocity.len(),
        );
    }
    let mut all = [[V::default(); 4]; 8];
    let mut shadows = all;
    let mut mesh_legs = [[mesh3d::P3::default(); 4]; 8];
    let mut hinge_axes = [mesh3d::P3::default(); 8];
    let mut steps = [0.; 8];
    for (i, knots) in all.iter_mut().enumerate() {
        let j = i % 4;
        let sign = if i < 4 { -1. } else { 1. };
        let root = if use_mesh {
            V::new(roots_x[j], sign * roots_y[j])
        } else {
            s.leg_base(i)
        };
        let nominal = s.leg_rest(i);
        let foot = (s.legs[i].foot - s.pos).rot(-s.heading) / z;
        let gait = if use_mesh {
            s.foot_lift(i)
        } else {
            (s.legs[i].progress * PI).sin().max(0.)
        };
        steps[i] = gait;
        if use_mesh {
            let root3 = point3(root, roots_z[j]);
            let toe3 = mesh3d::P3::from_xy(map(foot), gait * step_h * z + elevation);
            let rest_distance = (nominal - root).len().hypot(roots_z[j]) * z;
            let solve = mesh3d::solve_leg(mesh3d::LegIk {
                species,
                index: i,
                root: root3,
                toe: toe3,
                nominal: rest_distance,
                heading: s.heading + head_angle,
                gait,
                floor: elevation,
                suspension: (lift * 2.0).clamp(0., 1.),
            });
            mesh_legs[i] = solve.points;
            hinge_axes[i] = solve.hinge_axis;
            shadows[i] = solve.points.map(|p| V::new(p.x, p.y));
            *knots = solve.points.map(mesh3d::projected);
            continue;
        }

        // Two-bone inverse kinematics with root/foot distance, not a
        // pre-drawn silhouette. The tarsus stays attached to the endpoint.
        let flex_root = root + sway;
        let delta = foot - flex_root;
        let d = delta.len().max(0.01);
        let axis = delta / d;
        let normal = V::new(-axis.y, axis.x);
        let reach = (nominal - root).len().max(1.);
        let (l1, l2) = match species {
            Species::Wolf => (0.49, 0.59),
            Species::DarwinBark => {
                if j == 0 || j == 1 {
                    (0.48, 0.63)
                } else {
                    (0.51, 0.57)
                }
            }
            Species::Jumping => (0.50, 0.62),
        };
        let dist_scale = (d / (reach * (l1 + l2) * 0.995)).max(1.);
        let aa = reach * l1 * dist_scale;
        let bb = reach * l2 * dist_scale;
        let projection = ((aa * aa - bb * bb + d * d) / (2. * d)).clamp(0., aa);
        let rise = (aa * aa - projection * projection).max(0.).sqrt();
        let bend = if j < 2 { -sign } else { sign };
        let knee = flex_root + axis * projection + normal * (rise * bend * (0.90 + 0.10 * gait));
        let tibia_dir = (foot - knee).norm();
        let tibia_normal = V::new(-tibia_dir.y, tibia_dir.x);
        let hock = knee.lerp(foot, 0.72) + tibia_normal * (bend * (1.3 + gait * 0.9));

        shadows[i] = [map(root), map(knee), map(hock), map(foot)];
        *knots = [
            body(root),
            map(knee) + V::new(0., -(1.65 + gait * 2.2 + lift * 6.) * z),
            map(hock) + V::new(0., -(0.8 + gait * 3.0 + lift * 4.) * z),
            map(foot) + V::new(0., -(gait * 1.8 + lift * 3.) * z),
        ];
    }

    for (idx, knots) in shadows.iter().enumerate() {
        let grounded = (1. - steps[idx]) * (1. - lift);
        let contact = knots[3];
        c.stroke(
            contact,
            contact,
            1.00 * z,
            1.00 * z,
            [10., 10., 15.],
            0.40 * grounded * if use_mesh { shadow_ground } else { 1. },
        );
        if use_mesh {
            let cast = |p: mesh3d::P3| V::new(p.x + 0.16 * p.z, p.y + 0.24 * p.z);
            for (j, pair) in mesh_legs[idx].windows(2).enumerate() {
                let a = cast(pair[0]);
                let b = cast(pair[1]);
                let r = match species {
                    Species::DarwinBark => [1.50, 1.05, 0.54],
                    Species::Wolf => [1.72, 1.16, 0.65],
                    Species::Jumping => [1.85, 1.35, 0.72],
                }[j] * z;
                let blur = (0.35 + (pair[0].z + pair[1].z) * 0.035) * z;
                c.stroke(
                    a,
                    b,
                    r + blur,
                    (r * 0.68) + blur,
                    [9., 11., 15.],
                    0.045 * shadow_ground,
                );
                c.stroke(
                    a,
                    b,
                    r,
                    r * 0.65,
                    [10., 11., 14.],
                    0.105 * shadow_ground * (1. - steps[idx] * 0.28),
                );
            }
            continue;
        }
        for (j, pair) in knots.windows(2).enumerate() {
            c.stroke(
                offset(pair[0], 1.8 * z + lift * 3., 2.8 * z + lift * 7.),
                offset(pair[1], 1.4 * z + lift * 3., 2.1 * z + lift * 7.),
                (3. - j as f32 * 0.6 + lift) * z,
                (2.4 - j as f32 * 0.7 + lift) * z,
                [9., 11., 13.],
                0.16 * (1. - lift * 0.77) * (1. - steps[idx] * 0.44),
            );
        }
    }
    for i in 0..4 {
        let softness = i as f32 * 0.75;
        c.stroke(
            offset(map(center), 2. * z + lift * 3., 4. * z + lift * 7.),
            offset(map(thorax), 2. * z + lift * 3., 4. * z + lift * 7.),
            (ry * 0.84 + softness + lift * 2.) * z,
            (ty * 0.7 + softness + lift * 2.) * z,
            [12., 11., 12.],
            0.09 * if use_mesh {
                0.62 * shadow_ground
            } else {
                1. - lift * 0.80
            },
        );
    }

    if use_mesh {
        // The simulation owns actual approach, brush, flee and recovery. Tiny
        // palp/shaft motion is a tactile detail, not an alternate body path.
        let gesture = match s.gesture {
            Gesture::None => 0.,
            Gesture::Brush => 0.75,
            Gesture::Play => 0.60,
            Gesture::Scare => 0.42,
        } * s.gesture_strength.clamp(0., 1.);
        let hunt = s.food.as_ref().filter(|f| f.visible).map_or(0., |f| {
            let amount = match f.stage {
                HuntStage::Orient => 0.28,
                HuntStage::Stalk => 0.40,
                HuntStage::Chase => 0.20,
                HuntStage::Pounce => 0.16,
                HuntStage::Snared => 0.36,
                HuntStage::Secure => 0.85,
                HuntStage::Wrap => 0.95,
                HuntStage::Carry => 0.32,
                HuntStage::Feed => 0.84,
            };
            amount * (f.stage_age / 0.16).clamp(0., 1.)
        });
        let palp_bias = s.touch_point.map_or(0., |touch| {
            ((touch - s.pos).rot(-s.heading).y / (14. * z)).clamp(-1., 1.)
        });
        let brush_touch = if matches!(s.gesture, Gesture::Brush) {
            s.touch_point.map(world)
        } else {
            None
        };
        let brush_strength = if brush_touch.is_some() {
            s.gesture_strength.clamp(0., 1.)
        } else {
            0.
        };

        let pose = mesh3d::Pose {
            species,
            legs: mesh_legs,
            hinge_axes,
            body_offset,
            palp_activity: gesture.max(hunt),
            palp_phase: s.elapsed * 9.5,
            palp_bias,
            brush_touch,
            brush_strength,
            scale: z,
            elevation,
            head_yaw: s.heading + head_angle,
            abdomen_yaw: s.heading + abd_angle,
            roll,
            pitch,
        };
        if let Some(mesh) = mesh3d::paint(&pose, &body3, include_setae) {
            c.mesh_layer(&mesh);
            return c.px;
        }
    }

    for i in [3, 7, 2, 6, 1, 5, 0, 4] {
        limb(&mut c, all[i], z, i, species);
    }
    let (base, pale, dark, _) = sc(species);
    for side in [-1., 1.] {
        let p = center + V::new(-rx * 0.86, side * 2.);
        c.stroke(
            body(p),
            body(p + V::new(-3.1, side * 0.45)),
            1.2 * z,
            0.54 * z,
            base,
            1.,
        );
    }
    let breath = 1. + 0.012 * (s.elapsed * 2.4).sin() + 0.026 * knot;
    if species == Species::DarwinBark {
        // Irregular margin; uneven flattened folds cast their own shadows.
        c.sculpted(
            body(center),
            s.heading + abd_angle,
            rx * z,
            ry * z * breath,
            bark_profile,
            |u, v| abdomen_color(species, u, v),
        );
    } else {
        c.ellipsoid(
            body(center),
            s.heading + abd_angle,
            rx * z,
            ry * z * breath,
            |u, v| abdomen_color(species, u, v),
        );
    }
    body_hairs(&mut c, &body, center, (rx, ry * breath), z, species, true);
    c.ellipsoid(
        body(thorax),
        s.heading + head_angle,
        tx * z,
        ty * z,
        |u, v| {
            let fine = grain(u, v, 17., 214);
            let side = (1. - ((v.abs() - 0.61) / 0.17).abs()).max(0.);
            let ridge = (1. - (v / 0.20).abs()).max(0.);
            let groove = (0.5 + 0.5 * (u * 16. + v.abs() * 11.).cos()).powi(5);
            let val = match species {
                Species::Wolf => 0.25 + 0.52 * side + 0.37 * ridge + 0.13 * fine,
                Species::DarwinBark => 0.15 + grain(u, v, 5., 73) * 0.62,
                Species::Jumping => 0.04 + 0.21 * fine + 0.26 * side,
            };
            mix(
                mix(base, pale, val),
                dark,
                groove * 0.35 * (1. - u.abs()).max(0.),
            )
        },
    );
    body_hairs(&mut c, &body, thorax, (tx, ty), z, species, false);
    // Eye placement distinguishes families. Salticids' enlarged anterior
    // median lenses face forward; remaining lenses are small and lateral.
    for sign in [-1., 1.] {
        let (start, mut bend, mut tip, r) = match species {
            Species::Wolf => (
                V::new(14., sign * 4.8),
                V::new(19.5, sign * 6.0),
                V::new(22.9, sign * 4.2),
                1.45,
            ),
            Species::DarwinBark => (
                V::new(12.3, sign * 3.5),
                V::new(16., sign * 4.6),
                V::new(18.3, sign * 3.4),
                1.1,
            ),
            Species::Jumping => (
                V::new(12.5, sign * 5.8),
                V::new(17.25, sign * 6.9),
                V::new(19.3, sign * 5.4),
                2.0,
            ),
        };
        let leg = if sign < 0. { 0 } else { 4 };
        let fore = (s.legs[leg].foot - s.pos).rot(-s.heading) / z;
        let close = (1. - (fore - tip).len() / 22.).clamp(0., 1.);
        let nib = close * (0.45 + 0.55 * (s.elapsed * 8. + sign * 1.2).sin().abs()) + knot * 0.35;
        bend.x -= nib * 0.55;
        tip.x -= nib * 1.6;
        tip.y -= sign * nib * 1.0;
        c.stroke(body(start), body(bend), r * z, r * z * 0.87, base, 1.);
        c.ellipsoid(
            body(tip),
            s.heading + head_angle,
            r * z * 1.16,
            r * z * 0.87,
            |u, v| mix(base, pale, grain(u, v, 8., 52) * 0.58),
        );
        match species {
            Species::Wolf => {
                for (x, y, r) in [
                    (16.45, 2.0, 1.0),
                    (14., 3.9, 1.45),
                    (12.1, 6.2, 0.95),
                    (16.0, 5.7, 0.65),
                ] {
                    eye(&mut c, body(V::new(x, sign * y)), r * z, 0.)
                }
            }
            Species::DarwinBark => {
                for (x, y, r) in [
                    (14.5, 1.9, 0.7),
                    (13.2, 4.05, 0.62),
                    (10.8, 5.40, 0.53),
                    (12.6, 2.3, 0.55),
                ] {
                    eye(&mut c, body(V::new(x, sign * y)), r * z, 0.)
                }
            }
            Species::Jumping => {
                // Iridescent cheliceral cuticle and velvety fringe around glossy lenses.
                c.ellipsoid(
                    body(V::new(16., sign * 1.65)),
                    s.heading,
                    1.7 * z,
                    1.25 * z,
                    |u, v| {
                        mix(
                            [18., 28., 25.],
                            [32., 136., 119.],
                            (1. - (u * 0.8 + v * 0.28).abs()).clamp(0., 1.) * 0.78,
                        )
                    },
                );
                for (x, y, r) in [
                    (14.0, 3.2, 2.7),
                    (12.2, 7.1, 1.55),
                    (7.1, 9.0, 0.89),
                    (2.4, 8.0, 0.66),
                ] {
                    let p = body(V::new(x, sign * y));
                    c.ellipsoid(p, s.heading, (r + 0.47) * z, (r + 0.47) * z, |u, v| {
                        mix([33., 35., 35.], pale, grain(u, v, 8., 77) * 0.42)
                    });
                    eye(&mut c, p, r * z, 9.);
                }
            }
        }
    }
    c.px
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Bounds;
    #[test]
    fn all_species_are_distinct_and_premultiplied() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1920.,
            bottom: 1080.,
        };
        let mut s = Spider::new(b, V::default());
        let mut images = Vec::new();
        for species in [Species::Wolf, Species::DarwinBark, Species::Jumping] {
            s.set_species(species, b);
            for lift in [0., 0.8] {
                s.lift = lift;
                let img = spider(&s);
                assert!(img.iter().filter(|&&p| p >> 24 > 190).count() > 300);
                for &px in &img {
                    for shift in [0, 8, 16] {
                        assert!(((px >> shift) & 255) <= px >> 24)
                    }
                }
                if lift == 0. {
                    images.push(img)
                }
            }
            let image = physical_web(&s);
            assert_eq!(image.len(), (WEB_SIZE * WEB_SIZE) as usize);
            assert!(image.iter().all(|&p| p == 0));
        }
        assert_ne!(images[0], images[1]);
        assert_ne!(images[1], images[2]);
        assert_ne!(images[0], images[2]);
    }
    #[test]
    fn transparency_and_premultiplication() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1920.,
            bottom: 1080.,
        };
        let s = Spider::new(b, V::default());
        let v = spider(&s);
        assert_eq!(v.len(), (SIZE * SIZE) as usize);
        assert_eq!(v[0], 0);
        assert!(v.iter().filter(|&&v| v >> 24 > 190).count() > 350);
        for src in [v, physical_web(&s)] {
            for pixel in src {
                let a = pixel >> 24;
                for shift in [0, 8, 16] {
                    assert!(((pixel >> shift) & 255) <= a);
                }
            }
        }
    }
    #[test]
    fn web_layer_is_384_and_clips_to_its_own_bounds() {
        let mut c = Canvas::square(WEB_SIZE);
        web_silk(&mut c, V::new(-18., 192.), V::new(410., 192.), 0.2, false);
        assert_eq!(c.px.len(), (WEB_SIZE * WEB_SIZE) as usize);
        assert!(c.px[(192 * WEB_SIZE) as usize] >> 24 > 0);
        assert!(c.px[(192 * WEB_SIZE + WEB_SIZE - 1) as usize] >> 24 > 0);
        assert!(c.px[0] == 0);
    }

    #[test]
    fn actual_web_pixels_follow_solver_and_food_lifecycle() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1920.,
            bottom: 1080.,
        };
        let mut s = Spider::new(b, V::default());
        s.set_species(Species::DarwinBark, b);
        s.rebuild(b);
        assert!(physical_web(&s).iter().all(|&pix| pix == 0));
        for _ in 0..24 {
            if let Some(target) = s.threads.next_target() {
                s.threads.advance_at(target);
            }
        }
        let partial = physical_web(&s);
        assert!(partial.iter().any(|&pix| pix != 0));
        for _ in 0..1500 {
            if let Some(target) = s.threads.next_target() {
                s.threads.advance_at(target);
            } else {
                break;
            }
        }
        let complete = physical_web(&s);
        assert_eq!(complete.len(), (WEB_SIZE * WEB_SIZE) as usize);
        for &pixel in &complete {
            for shift in [0, 8, 16] {
                assert!(((pixel >> shift) & 255) <= pixel >> 24);
            }
        }
        let origin =
            s.threads.surface_center() - V::new(WEB_SIZE as f32 / 2., WEB_SIZE as f32 / 2.);
        for (a, b, _, _) in s.threads.web_lines() {
            for p in [a - origin, b - origin] {
                assert!(
                    p.x >= 0. && p.y >= 0. && p.x < WEB_SIZE as f32 && p.y < WEB_SIZE as f32,
                    "physical endpoint clipped: {p:?}"
                );
            }
        }
        assert!(
            complete.iter().filter(|&&pix| pix > 0).count()
                > partial.iter().filter(|&&pix| pix > 0).count()
        );
        let (a, endpoint, _) = s.threads.segments().next().expect("actual strand");
        let center = a.lerp(endpoint, 0.5);
        assert!(s.threads.grab(center));
        s.threads.drag(center + V::new(12., 13.));
        for _ in 0..20 {
            s.threads.tick(0.016, center + V::new(12., 13.));
        }
        assert_ne!(complete, physical_web(&s));
        s.threads.release();
        let untethered = spider(&s);
        s.tether = Some(s.pos + V::new(0., -92.));
        let tethered = spider(&s);
        assert_ne!(tethered, untethered);
        assert!(tethered[(36 * SIZE + 128) as usize] >> 24 > 0);
        s.tether = None;
        assert!(food(&s).iter().all(|&pix| pix == 0));
        assert!(s.offer_food(b, s.pos));
        if let Some(f) = s.food.as_mut() {
            f.pos = s.pos;
            f.visible = true;
            f.phase = 0.;
        }
        let live = food(&s);
        assert!(live.iter().any(|&v| v != 0));
        if let Some(f) = s.food.as_mut() {
            f.phase = 0.8;
        }
        assert!(
            food(&s).iter().filter(|&&pix| pix > 0).count()
                < live.iter().filter(|&&pix| pix > 0).count()
        );
        if let Some(f) = s.food.as_mut() {
            f.visible = false;
        }
        assert!(food(&s).iter().all(|&pix| pix == 0));
    }

    #[test]
    fn visual_play_silk_reaches_target_without_changing_physical_web() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1920.,
            bottom: 1080.,
        };
        let mut s = Spider::new(b, V::default());
        let idle = spider(&s);
        let physical = physical_web(&s);
        let end = s.pos + V::new(94., -59.);
        s.set_play_line(Some(end));
        let line = spider(&s);
        assert_ne!(idle, line);
        assert_eq!(physical, physical_web(&s));
        assert!(line[((128 - 59) * SIZE + 128 + 94) as usize] >> 24 > 0);
        s.set_play_line(None);
        assert_eq!(spider(&s), idle);
        let knots = [
            V::new(5., 5.),
            V::new(45., 22.),
            V::new(66., 49.),
            V::new(58., 81.),
        ];
        let path = rounded_path(knots);
        let tail = path.last().unwrap();
        assert!((tail.a + tail.d * tail.l - knots[3]).len() < 0.001);
        assert!(tube_radius(0.95) < tube_radius(0.40));
    }

    #[test]
    fn all_corner_surfaces_fit_and_anchor_on_two_real_screen_edges() {
        use crate::sim::web_physics::Corner;
        let b = Bounds {
            left: -300.,
            top: 40.,
            right: 900.,
            bottom: 840.,
        };
        let mut s = Spider::new(b, V::default());
        s.set_species(Species::DarwinBark, b);
        for corner in [
            Corner::TopLeft,
            Corner::TopRight,
            Corner::BottomLeft,
            Corner::BottomRight,
        ] {
            s.web = s.threads.reset_corner(b, corner, Species::DarwinBark);
            for _ in 0..4000 {
                if let Some(target) = s.threads.next_target() {
                    s.threads.advance_at(target);
                } else {
                    break;
                }
            }
            assert!(s.threads.complete());
            let origin =
                s.threads.surface_center() - V::new(WEB_SIZE as f32 * 0.5, WEB_SIZE as f32 * 0.5);
            let pixels = physical_web(&s);
            let mut xedge = false;
            let mut yedge = false;
            let x = match corner {
                Corner::TopLeft | Corner::BottomLeft => b.left,
                _ => b.right,
            };
            let y = match corner {
                Corner::TopLeft | Corner::TopRight => b.top,
                _ => b.bottom,
            };
            let mut fine = false;
            let mut support = false;
            for (a, b, _, capture) in s.threads.web_lines() {
                fine |= capture;
                support |= !capture;
                for p in [a, b] {
                    xedge |= (p.x - x).abs() < 13.;
                    yedge |= (p.y - y).abs() < 13.;
                    let q = p - origin;
                    assert!(
                        q.x >= 0. && q.y >= 0. && q.x < WEB_SIZE as f32 && q.y < WEB_SIZE as f32
                    );
                    let i = q.x as i32;
                    let j = q.y as i32;
                    let mut visible = false;
                    for py in (j - 1).max(0)..=(j + 1).min(WEB_SIZE - 1) {
                        for px in (i - 1).max(0)..=(i + 1).min(WEB_SIZE - 1) {
                            visible |= pixels[(py * WEB_SIZE + px) as usize] >> 24 > 0;
                        }
                    }
                    assert!(
                        visible,
                        "physical strand endpoint missing: {corner:?} {q:?}"
                    );
                }
            }
            assert!(xedge && yedge && fine && support);
        }
    }

    #[test]
    fn each_species_mesh_follows_live_walking_joint_poses() {
        use crate::sim::web_physics::Corner;
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1400.,
            bottom: 900.,
        };
        let far = V::new(-500., -500.);
        for species in [Species::Wolf, Species::DarwinBark, Species::Jumping] {
            assert!(model_available(species));
            let mut s = Spider::new(b, far);
            s.set_species(species, b);
            if species == Species::DarwinBark {
                s.set_web_corner(b, Some(Corner::TopLeft), far);
            } else {
                s.set_web_enabled(false);
            }
            let mut first = None;
            let mut changed = false;
            for i in 0..1800 {
                s.tick(1. / 60., far, b);
                if i % 11 == 0 && s.velocity.len() > 3. && (0..8).any(|leg| s.foot_lift(leg) > 0.20)
                {
                    let img = spider(&s);
                    if let Some(ref before) = first {
                        if &img != before {
                            changed = true;
                            break;
                        }
                    } else {
                        first = Some(img);
                    }
                }
            }
            assert!(
                changed,
                "{species:?}: no two raised-foot walking mesh samples found"
            );
        }
    }

    #[test]
    fn physical_setae_assets_load_and_follow_species_model() {
        use crate::sim::{Bounds, Species, Spider};
        let bounds = Bounds {
            left: 0.,
            top: 0.,
            right: 1400.,
            bottom: 900.,
        };
        let mut s = Spider::new(bounds, V::default());
        for species in [Species::Wolf, Species::DarwinBark, Species::Jumping] {
            s.set_species(species, bounds);
            let count = physical_setae_count(species);
            assert!(count >= 1700, "{species:?}: missing hair guides");
            let smooth = spider_without_setae(&s);
            let hairy = spider(&s);
            let changed = smooth.iter().zip(&hairy).filter(|(a, b)| a != b).count();
            assert!(changed >= 60, "{species:?}: setae not visible");
            let added = smooth
                .iter()
                .zip(&hairy)
                .filter(|(a, b)| (**a >> 24) == 0 && (**b >> 24) > 0)
                .count();
            assert!(
                added > 0,
                "{species:?}: physical silhouette did not acquire hair"
            );
            for p in hairy {
                for shift in [0, 8, 16] {
                    assert!(((p >> shift) & 255) <= p >> 24)
                }
            }
        }
    }

    #[test]
    fn prey_types_wrap_lifecycle_and_brush_are_real_render_states() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1400.,
            bottom: 900.,
        };
        let mut s = Spider::new(b, V::default());
        s.set_species(Species::DarwinBark, b);
        assert!(s.offer_food(b, s.pos));
        let far = s.pos + V::new(73., -38.);
        if let Some(f) = s.food.as_mut() {
            f.pos = far;
            f.kind = PreyKind::Fly;
            f.stage = HuntStage::Chase;
            f.heading = 0.35;
            f.velocity = V::new(20., 4.);
            f.wrap_progress = 0.;
        }
        let fly = food(&s);
        if let Some(f) = s.food.as_mut() {
            f.kind = PreyKind::Beetle;
        }
        let beetle = food(&s);
        assert_ne!(fly, beetle);
        if let Some(f) = s.food.as_mut() {
            f.kind = PreyKind::Fly;
            f.stage = HuntStage::Secure;
        }
        let secure = spider(&s);
        let free = food(&s);
        if let Some(f) = s.food.as_mut() {
            f.stage = HuntStage::Wrap;
            f.wrap_progress = 0.78;
        }
        let bundle = food(&s);
        let wrap = spider(&s);
        assert_ne!(free, bundle);
        assert_ne!(secure, wrap);
        let at = ((128 - 38) * SIZE + 128 + 73) as usize;
        assert!(wrap[at] >> 24 > 0);
        if let Some(f) = s.food.as_mut() {
            f.stage = HuntStage::Carry;
        }
        assert_ne!([wrap[at] >> 24], [spider(&s)[at] >> 24]);
        s.food = None;
        let idle = spider(&s);
        s.gesture = Gesture::Brush;
        s.gesture_strength = 1.;
        s.touch_point = Some(s.pos + V::new(5., 2.));
        let brush = spider(&s);
        assert_ne!(idle, brush);
        assert!((s.touch_point.unwrap() - (s.pos + V::new(5., 2.))).len() < 0.001);
    }
}

use std::ops::{Add, Div, Mul, Sub};
#[path = "care.rs"]
pub mod care;
#[path = "web.rs"]
pub mod web_physics;
use care::Care;
use web_physics::{Corner, PreyGrip, WebPhysics};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreyKind {
    Fly,
    Beetle,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HuntStage {
    Orient,
    Stalk,
    Chase,
    Pounce,
    Snared,
    Secure,
    Wrap,
    Carry,
    Feed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    None,
    Brush,
    Play,
    Scare,
}
#[derive(Clone, Copy, Debug)]
pub struct Food {
    pub pos: V,
    pub phase: f32,
    pub visible: bool,
    pub velocity: V,
    pub heading: f32,
    pub kind: PreyKind,
    pub stage: HuntStage,
    pub stage_age: f32,
    pub wrap_progress: f32,
    origin: V,
    grip: Option<PreyGrip>,
    carried: bool,
    change_after: f32,
}
impl Food {
    fn stage(&mut self, s: HuntStage) {
        if self.stage != s {
            self.stage = s;
            self.stage_age = 0.;
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct V {
    pub x: f32,
    pub y: f32,
}
impl V {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn len(self) -> f32 {
        self.x.hypot(self.y)
    }
    pub fn norm(self) -> Self {
        self / self.len().max(0.001)
    }
    pub fn rot(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self::new(self.x * c - self.y * s, self.x * s + self.y * c)
    }
    pub fn lerp(self, t: Self, k: f32) -> Self {
        self + (t - self) * k
    }
}
impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.y + b.y)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.y - b.y)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, b: f32) -> Self {
        Self::new(self.x * b, self.y * b)
    }
}
impl Div<f32> for V {
    type Output = Self;
    fn div(self, b: f32) -> Self {
        Self::new(self.x / b, self.y / b)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}
impl Bounds {
    pub fn clamp(self, v: V, pad: f32) -> V {
        let mx = (self.left + self.right) * 0.5;
        let my = (self.top + self.bottom) * 0.5;
        V::new(
            v.x.clamp((self.left + pad).min(mx), (self.right - pad).max(mx)),
            v.y.clamp((self.top + pad).min(my), (self.bottom - pad).max(my)),
        )
    }
    pub fn center(self) -> V {
        V::new(
            (self.left + self.right) * 0.5,
            (self.top + self.bottom) * 0.5,
        )
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Leg {
    pub foot: V,
    start: V,
    dest: V,
    pub progress: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Wolf,
    DarwinBark,
    Jumping,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Wander,
    Rest,
    Stalk,
    Flee,
    Pounce,
    Returning,
    Weave,
    Crouch,
    Land,
    Watch,
    Groom,
    Probe,
    Hub,
    Feed,
    Swing,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motive {
    Explore,
    Ambush,
    Scan,
    Avoid,
    Recover,
    Feed,
    Groom,
    Weave,
    Monitor,
    Investigate,
    Swing,
    Approach,
}
#[derive(Clone, Copy, Debug)]
pub struct BehaviorSnapshot {
    pub motive: Motive,
    pub energy: f32,
    pub vigilance: f32,
    pub habituation: f32,
    pub curiosity: f32,
    pub bout_age: f32,
    pub action_count: u32,
    pub hunt: Option<HuntStage>,
    pub gesture: Gesture,
    pub gesture_strength: f32,
}
pub struct Spider {
    pub pos: V,
    pub velocity: V,
    pub heading: f32,
    pub legs: [Leg; 8],
    pub mode: Mode,
    pub size: f32,
    pub web: V,
    pub web_corner: Corner,
    pub web_auto: bool,
    corner_planned: bool,
    corner_visits: [u8; 4],
    pub silk: f32,
    pub web_enabled: bool,
    pub elapsed: f32,
    pub species: Species,
    pub tease: bool,
    pub lift: f32,
    pub crouch: f32,
    pub gait: f32,
    pub silk_anchor: V,
    pub threads: WebPhysics,
    pub care: Care,
    pub food: Option<Food>,
    pub gesture: Gesture,
    pub gesture_strength: f32,
    pub touch_point: Option<V>,
    brush_contact: f32,
    play_contact: f32,
    next_gesture: f32,
    scare_gesture_after: f32,
    jump_margin: f32,
    edge_knot: Option<V>,
    pub tether: Option<V>,
    pub tether_tension: f32,
    swing_web_anchor: bool,
    pub play_line: Option<V>,
    pub attaching: f32,
    pub body_sway: f32,
    angular_velocity: f32,
    knot_dwell: f32,
    resume_weave: bool,
    next_weave_alarm: f32,
    swing_angle: f32,
    swing_omega: f32,
    swing_length: f32,
    land_start_lift: f32,
    next_swing: f32,
    next_defense: f32,
    next_feed: f32,
    target: V,
    mode_time: f32,
    next_web: f32,
    prev_cursor: V,
    rng: u64,
    cursor_speed: f32,
    phase: usize,
    next_curiosity: f32,
    curious_until: f32,
    quiet: f32,
    idle_time: f32,
    takeoff: [V; 8],
    jump_time: f32,
    flee_after: f32,
    scan_heading: f32,
    vib_until: f32,
    energy: f32,
    vigilance: f32,
    habituation: f32,
    curiosity: f32,
    groom_need: f32,
    last_interest: V,
    post_meal_until: f32,
    action_count: u32,
    scan_goal: f32,
    scan_until: f32,
    scan_remaining: u8,
    alarm_until: f32,
    watch_alert: bool,
    visited: [V; 4],
    visited_index: usize,
    monitor_after: f32,
    probe_point: V,
    probe_wait: f32,
    probe_self: bool,
    probe_tapped: bool,
    next_prey_pulse: f32,
}
fn angle_delta(a: f32, b: f32) -> f32 {
    (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
fn side(i: usize) -> f32 {
    if i < 4 {
        -1.
    } else {
        1.
    }
}
pub fn leg_base(i: usize) -> V {
    let j = i % 4;
    V::new([13., 8., 1., -6.][j], [5.7, 7.5, 7.5, 5.5][j] * side(i))
}
pub fn leg_rest(i: usize) -> V {
    let j = i % 4;
    V::new([40., 23., -11., -36.][j], [27., 43., 43., 29.][j] * side(i))
}
impl Spider {
    pub fn new(b: Bounds, cursor: V) -> Self {
        let pos = b.clamp(V::new(b.right - 210., b.bottom - 220.), 80.);
        let mut s = Self {
            pos,
            velocity: V::default(),
            heading: -2.,
            legs: [Leg::default(); 8],
            mode: Mode::Wander,
            size: 1.,
            web: b.clamp(V::new(b.right - 155., b.bottom - 155.), 125.),
            web_corner: Corner::BottomRight,
            web_auto: true,
            corner_planned: false,
            corner_visits: [0; 4],
            silk: 0.,
            web_enabled: true,
            elapsed: 0.,
            species: Species::Wolf,
            tease: true,
            lift: 0.,
            crouch: 0.,
            gait: 0.,
            silk_anchor: pos,
            threads: WebPhysics::new(
                b.clamp(V::new(b.right - 155., b.bottom - 155.), 125.),
                Species::Wolf,
            ),
            care: Care::new(),
            food: None,
            gesture: Gesture::None,
            gesture_strength: 0.,
            touch_point: None,
            brush_contact: 0.,
            play_contact: 0.,
            next_gesture: 0.,
            scare_gesture_after: 0.,
            jump_margin: 80.,
            edge_knot: None,
            tether: None,
            tether_tension: 0.,
            swing_web_anchor: false,
            play_line: None,
            attaching: 0.,
            body_sway: 0.,
            angular_velocity: 0.,
            knot_dwell: 0.,
            resume_weave: false,
            next_weave_alarm: 0.,
            swing_angle: 0.,
            swing_omega: 0.,
            swing_length: 0.,
            land_start_lift: 0.,
            next_swing: 190.,
            next_defense: 0.,
            next_feed: 0.,
            target: b.center(),
            mode_time: 0.,
            next_web: 30.,
            prev_cursor: cursor,
            rng: 0x9e3779b97f4a7c15,
            cursor_speed: 0.,
            phase: 0,
            next_curiosity: 13.,
            curious_until: 3.5,
            quiet: 0.,
            idle_time: 1.4,
            takeoff: [pos; 8],
            jump_time: 0.24,
            flee_after: 0.,
            scan_heading: -2.,
            vib_until: 0.,
            energy: 0.9,
            vigilance: 0.12,
            habituation: 0.,
            curiosity: 0.6,
            groom_need: 0.,
            last_interest: cursor,
            post_meal_until: 0.,
            action_count: 0,
            scan_goal: -2.,
            scan_until: 0.,
            scan_remaining: 0,
            alarm_until: 0.,
            watch_alert: false,
            visited: [pos; 4],
            visited_index: 0,
            monitor_after: 20.,
            probe_point: pos,
            probe_wait: 0.,
            probe_self: false,
            probe_tapped: false,
            next_prey_pulse: 0.,
        };
        s.web = s.threads.reset_corner(b, s.web_corner, s.species);
        s.replant();
        s
    }
    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng as u32) as f32 / u32::MAX as f32
    }
    pub fn world(&self, v: V) -> V {
        self.pos + v.rot(self.heading) * self.size
    }
    pub fn leg_base(&self, i: usize) -> V {
        let p = leg_base(i);
        match self.species {
            Species::Wolf => p,
            Species::DarwinBark => V::new(p.x * 0.91, p.y * 0.85),
            Species::Jumping => V::new(p.x * 0.85, p.y * 1.12),
        }
    }
    pub fn leg_rest(&self, i: usize) -> V {
        let j = i % 4;
        let s = side(i);
        match self.species {
            Species::Wolf => leg_rest(i),
            Species::DarwinBark => V::new([48., 36., -13., -41.][j], [33., 45., 35., 33.][j] * s),
            Species::Jumping => V::new([29., 17., -10., -33.][j], [21., 29., 32., 24.][j] * s),
        }
    }
    /// Model-space envelope from the same anatomical rest pose as the rig.
    pub fn leg_reach_limit(&self, i: usize) -> f32 {
        let nominal = (self.leg_rest(i) - self.leg_base(i)).len();
        nominal * 1.27 + 1.0
    }
    fn toe_violation(&self, i: usize, foot: V, pos: V, heading: f32) -> f32 {
        let f = (foot - pos).rot(-heading) / self.size;
        let hip = self.leg_base(i);
        let reach = (f - hip).len();
        (reach - self.leg_reach_limit(i)).max(0.) + (2.0 - side(i) * f.y).max(0.) * 1.6
    }
    fn legal_toe(&self, i: usize, p: V) -> V {
        let hip = self.leg_base(i);
        let mut f = (p - self.pos).rot(-self.heading) / self.size;
        f.y = side(i) * (side(i) * f.y).max(2.6);
        let delta = f - hip;
        let limit = self.leg_reach_limit(i) - 0.65;
        if delta.len() > limit {
            f = hip + delta.norm() * limit;
        }
        self.world(f)
    }
    fn supported_pose(&self, old: V, old_h: f32, proposed: V, proposed_h: f32) -> (V, f32) {
        // A planted tarsus is a hard contact, not a texture anchored to the body.
        // If continuing this turn would drag a limb through the body or overextend it,
        // delay torso movement until the gait schedule has moved that foot.
        let within = |t: f32| {
            let p = old.lerp(proposed, t);
            let h = old_h + (proposed_h - old_h) * t;
            (0..8).all(|i| {
                let l = &self.legs[i];
                l.progress < 1.
                    || self.toe_violation(i, l.foot, p, h)
                        <= self.toe_violation(i, l.foot, old, old_h) + 0.006
            })
        };
        if within(1.) {
            return (proposed, proposed_h);
        }
        let (mut lo, mut hi) = (0., 1.);
        for _ in 0..9 {
            let m = (lo + hi) * 0.5;
            if within(m) {
                lo = m;
            } else {
                hi = m;
            }
        }
        (old.lerp(proposed, lo), old_h + (proposed_h - old_h) * lo)
    }
    /// Relative toe lift for a grounded walking step: planted endpoints are always zero.
    /// In airborne modes the renderer raises the full body and toes using lift instead.
    pub fn foot_lift(&self, i: usize) -> f32 {
        let Some(leg) = self.legs.get(i) else {
            return 0.;
        };
        if matches!(self.mode, Mode::Pounce | Mode::Swing)
            || leg.progress <= 0.
            || leg.progress >= 1.
        {
            return 0.;
        }
        (std::f32::consts::PI * leg.progress)
            .sin()
            .max(0.)
            .powf(1.35)
    }
    /// Local roll about the fore-aft body axis, in radians, for the 3D pose only.
    pub fn body_roll(&self) -> f32 {
        if self.mode == Mode::Swing {
            let t = (self.mode_time / 0.32).clamp(0., 1.);
            return (-self.swing_angle * 0.18).clamp(-0.20, 0.20) * t * t * (3. - 2. * t);
        }
        if self.mode == Mode::Pounce {
            return 0.;
        }
        let moving = (self.velocity.len() / (70. * self.size)).clamp(0., 1.);
        (-self.angular_velocity * 0.019 + 0.045 * (self.gait + 0.6).sin() * moving)
            .clamp(-0.13, 0.13)
    }
    /// Local fore-aft pitch in radians. Launch rises, touchdown pitches forward.
    /// Ground gait stays nearly level, with only a small crouch/feeding tilt.
    pub fn body_pitch(&self) -> f32 {
        match self.mode {
            Mode::Pounce => {
                let t = (self.mode_time / self.jump_time.max(0.01)).clamp(0., 1.);
                (0.18 * (1. - 2. * t) * self.lift).clamp(-0.18, 0.18)
            }
            Mode::Swing => {
                let t = (self.mode_time / 0.32).clamp(0., 1.);
                0.08 * self.swing_angle.cos() * t * t * (3. - 2. * t)
            }
            Mode::Crouch | Mode::Land | Mode::Feed => -0.10 * self.crouch.clamp(0., 1.),
            _ => {
                let moving = (self.velocity.len() / (65. * self.size)).clamp(0., 1.);
                (0.025 * (2. * self.gait).sin() * moving - 0.045 * self.attaching)
                    .clamp(-0.09, 0.09)
            }
        }
    }
    pub fn replant(&mut self) {
        for i in 0..8 {
            let p = self.world(self.leg_rest(i));
            self.legs[i] = Leg {
                foot: p,
                start: p,
                dest: p,
                progress: 1.,
            };
        }
    }
    pub fn resize(&mut self, size: f32) {
        self.size = size.clamp(0.6, 1.7);
        self.replant();
    }
    pub fn behavior(&self) -> BehaviorSnapshot {
        let motive = match self.mode {
            Mode::Wander => Motive::Explore,
            Mode::Rest
                if self.species == Species::Wolf
                    && self.energy > 0.42
                    && self.vigilance < 0.43
                    && self.elapsed >= self.post_meal_until =>
            {
                Motive::Ambush
            }
            Mode::Rest | Mode::Land => Motive::Recover,
            Mode::Watch if self.watch_alert => Motive::Avoid,
            Mode::Watch => Motive::Scan,
            Mode::Flee => Motive::Avoid,
            Mode::Stalk | Mode::Crouch | Mode::Pounce => Motive::Approach,
            Mode::Feed => Motive::Feed,
            Mode::Returning | Mode::Weave => Motive::Weave,
            Mode::Hub => Motive::Monitor,
            Mode::Probe if self.probe_self => Motive::Monitor,
            Mode::Probe => Motive::Investigate,
            Mode::Groom => Motive::Groom,
            Mode::Swing => Motive::Swing,
        };
        BehaviorSnapshot {
            motive,
            energy: self.energy,
            vigilance: self.vigilance,
            habituation: self.habituation,
            curiosity: self.curiosity,
            bout_age: self.mode_time,
            action_count: self.action_count,
            hunt: self.food.map(|f| f.stage),
            gesture: self.gesture,
            gesture_strength: self.gesture_strength,
        }
    }
    // Drives evolve from observed stimulus and ongoing motor work. Habituation is
    // short-term familiarity, distinct from the relationship's persisted trust.
    fn update_drives(&mut self, dt: f32, cursor: V, d: f32) {
        let speed = self.cursor_speed;
        let pace = (self.velocity.len() / self.size / 120.).clamp(0., 1.);
        let calm_near = (50.0..230.).contains(&d) && speed < 115.;
        if calm_near {
            let rate = if self.species == Species::Jumping {
                0.09
            } else {
                0.047
            };
            self.habituation += (1. - self.habituation) * rate * dt;
        } else if d > 340. {
            self.habituation = (self.habituation - 0.008 * dt).max(0.);
        }
        let danger = (1. - d / 130.).clamp(0., 1.) * (speed / 650.).clamp(0., 1.);
        let vigilance = (self.care.stress / 100. * 0.68 + danger * 0.9).clamp(0., 1.);
        let blend = if vigilance > self.vigilance {
            3.8
        } else {
            0.32
        };
        self.vigilance += (vigilance - self.vigilance) * (1. - (-blend * dt).exp());
        let novel = ((cursor - self.last_interest).len() / (95. * self.size)).clamp(0., 1.);
        let salient = if d < 285. {
            (1. - d / 285.) * novel
        } else {
            0.
        };
        let target = (0.2 + 0.30 * self.care.hunger / 100. + 0.65 * salient
            - 0.48 * self.habituation
            - 0.38 * self.vigilance)
            .clamp(0., 1.);
        self.curiosity += (target - self.curiosity) * (1. - (-dt * 0.8).exp());
        let drain = match self.mode {
            Mode::Flee => 0.07,
            Mode::Pounce | Mode::Swing => 0.035,
            Mode::Wander | Mode::Stalk | Mode::Probe | Mode::Returning => 0.004 + pace * 0.014,
            Mode::Weave => {
                if self.knot_dwell > 0. {
                    -0.009
                } else {
                    0.002 + pace * 0.0025
                }
            }
            Mode::Feed if self.food.is_some_and(|f| f.phase == 0.) => 0.005 + pace * 0.012,
            _ => -0.018,
        };
        self.energy = (self.energy - drain * dt).clamp(0., 1.);
        if pace > 0.12 {
            self.groom_need = (self.groom_need + dt * (0.005 + 0.013 * pace)).min(1.);
        }
    }
    fn start_watch(&mut self, cursor: V, alert: bool) {
        self.target = self.pos;
        self.set_mode(Mode::Watch);
        self.watch_alert = alert;
        self.scan_remaining = if alert {
            0
        } else if self.species == Species::Jumping {
            1 + (self.random() > 0.55) as u8
        } else {
            0
        };
        let rel = cursor - self.pos;
        self.scan_goal = if alert || rel.len() < 220. * self.size && self.habituation < 0.55 {
            rel.y.atan2(rel.x)
        } else {
            self.heading
                + (if self.random() > 0.5 { 1. } else { -1. }) * (0.35 + self.random() * 0.8)
        };
        self.scan_until = self.elapsed
            + if alert {
                0.4
            } else {
                0.75 + self.random() * 1.4
            };
        if alert {
            self.alarm_until = self.elapsed + 0.28;
            self.curious_until = 0.;
        }
    }
    /// A probing tarsus can sample only a nearby structural strand, not the far source.
    fn local_probe_contact(&self, goal: V) -> Option<V> {
        let mut best = None;
        let mut score = f32::INFINITY;
        for (a, b, _, capture) in self.threads.web_lines() {
            if capture {
                continue;
            }
            for toe in [self.legs[0].foot, self.legs[4].foot] {
                let d = b - a;
                let v = toe - a;
                let denom = (d.x * d.x + d.y * d.y).max(0.0001);
                let t = ((v.x * d.x + v.y * d.y) / denom).clamp(0., 1.);
                let p = a + d * t;
                let distance = (p - toe).len();
                if distance > 12. * self.size {
                    continue;
                }
                let cost = distance + 0.12 * (p - goal).len();
                if cost < score {
                    score = cost;
                    best = Some(p);
                }
            }
        }
        best
    }
    fn begin_probe(&mut self, b: Bounds, point: V, own: bool) {
        self.probe_point = point;
        self.probe_self = own;
        self.probe_tapped = false;
        self.probe_wait = 0.;
        let v = point - self.web;
        self.target = if own {
            self.web
        } else {
            b.clamp(
                self.web + v.norm() * v.len().min(38. * self.size),
                6. * self.size,
            )
        };
        self.set_mode(Mode::Probe);
    }
    fn set_mode(&mut self, m: Mode) {
        if self.mode != m {
            self.mode = m;
            self.action_count = self.action_count.saturating_add(1);
            if m == Mode::Hub {
                self.monitor_after = self.elapsed + 13. + self.random() * 14.;
            }
            self.mode_time = 0.;
            self.scan_heading = self.heading;
        }
    }
    fn pause(&mut self) {
        self.target = self.pos;
        self.set_mode(Mode::Rest);
        self.watch_alert = false;
        // Shortened desktop-time representations of natural waiting bouts.
        let appetite = (self.care.hunger / 100.).clamp(0., 1.);
        self.idle_time = match self.species {
            Species::Wolf => 4. + (1. - appetite) * 9. + self.random() * 6.,
            Species::Jumping => 1.4 + self.random() * 3.1,
            Species::DarwinBark => 3. + self.random() * 5.,
        };
        if self.vigilance > 0.45 || self.energy < 0.35 {
            self.idle_time += 2. + 5. * (1. - self.energy);
        }
        if self.elapsed < self.post_meal_until {
            self.idle_time = self.idle_time.max(self.post_meal_until - self.elapsed);
        }
    }
    pub fn set_species(&mut self, s: Species, b: Bounds) {
        if s == self.species {
            return;
        }
        self.species = s;
        self.play_line = None;
        self.attaching = 0.;
        self.knot_dwell = 0.;
        self.resume_weave = false;
        self.next_weave_alarm = 0.;
        self.web = self.threads.reset_corner(b, self.web_corner, s);
        if self.web_auto {
            self.corner_planned = false;
        }
        self.food = None;
        self.gesture = Gesture::None;
        self.gesture_strength = 0.;
        self.touch_point = None;
        self.brush_contact = 0.;
        self.play_contact = 0.;
        self.tether = None;
        self.tether_tension = 0.;
        self.swing_web_anchor = false;
        self.next_swing = self.elapsed + 190.;
        self.energy = 0.9;
        self.vigilance = 0.12;
        self.habituation = 0.;
        self.curiosity = 0.6;
        self.groom_need = 0.;
        self.last_interest = self.prev_cursor;
        self.post_meal_until = 0.;
        self.visited = [self.pos; 4];
        self.monitor_after = self.elapsed + 20.;
        self.silk = 0.;
        self.lift = 0.;
        self.crouch = 0.;
        self.gait = 0.;
        self.silk_anchor = self.pos;
        self.velocity = V::default();
        self.vib_until = 0.;
        self.flee_after = 0.;
        self.curious_until = self.elapsed + 3.5;
        self.next_curiosity = self.elapsed + 13.;
        self.next_web = if s == Species::DarwinBark {
            self.elapsed
        } else {
            self.elapsed + 30.
        };
        self.pause();
        if s == Species::DarwinBark {
            self.web_enabled = true;
            self.rebuild(b);
        }
        self.replant();
    }
    pub fn set_play_line(&mut self, p: Option<V>) {
        self.play_line = p.filter(|v| v.x.is_finite() && v.y.is_finite());
    }
    /// Host can reset sampling on focus/modal transitions without creating a false sudden mouse motion.
    pub fn reset_cursor_sample(&mut self, cursor: V) {
        self.prev_cursor = cursor;
        self.cursor_speed = 0.;
    }
    pub fn set_tease(&mut self, on: bool) {
        self.tease = on;
        if !on {
            self.play_line = None;
        }
        if !on {
            self.curious_until = 0.;
            if matches!(self.mode, Mode::Stalk | Mode::Crouch) {
                self.crouch = 0.;
                self.pause();
            }
        } else {
            self.curious_until = self.elapsed + 2.8;
            self.next_curiosity = self.elapsed + 16.;
        }
    }
    pub fn nudge(&mut self, p: V, b: Bounds) {
        self.pos = b.clamp(p, 80. * self.size);
        self.play_line = None;
        self.attaching = 0.;
        self.knot_dwell = 0.;
        self.tether = None;
        self.tether_tension = 0.;
        self.swing_web_anchor = false;
        self.velocity = V::default();
        self.lift = 0.;
        self.crouch = 0.;
        self.replant();
        self.pause();
    }
    pub fn set_web_enabled(&mut self, enabled: bool) {
        self.web_enabled = enabled;
        if !enabled {
            if let Some(mut f) = self.food {
                if let Some(grip) = f.grip.take() {
                    self.threads.release_prey(grip);
                    f.stage(HuntStage::Orient);
                    f.origin = f.pos;
                    f.wrap_progress = 0.;
                    self.food = Some(f);
                }
            }
            self.attaching = 0.;
            self.knot_dwell = 0.;
            self.resume_weave = false;
        }
        if !enabled && self.mode == Mode::Swing {
            self.tether = None;
            self.tether_tension = 0.;
            self.swing_web_anchor = false;
            self.lift = 0.;
            self.pause();
        }
        if !enabled && matches!(self.mode, Mode::Returning | Mode::Weave | Mode::Hub) {
            self.pause();
        }
    }
    fn corner_index(c: Corner) -> usize {
        match c {
            Corner::TopLeft => 0,
            Corner::TopRight => 1,
            Corner::BottomLeft => 2,
            Corner::BottomRight => 3,
        }
    }
    fn choose_corner(&self, b: Bounds, cursor: V, rotate: bool) -> Corner {
        // Prefer quiet work-area edges outside the active pointer zone. A modest travel
        // penalty means a first web is nearby when the mouse is on the far side.
        let corners = [
            (Corner::TopLeft, V::new(b.left, b.top)),
            (Corner::TopRight, V::new(b.right, b.top)),
            (Corner::BottomLeft, V::new(b.left, b.bottom)),
            (Corner::BottomRight, V::new(b.right, b.bottom)),
        ];
        let diagonal = V::new(b.right - b.left, b.bottom - b.top).len().max(1.);
        let mut best = (self.web_corner, f32::NEG_INFINITY);
        for (c, point) in corners {
            if rotate && c == self.web_corner {
                continue;
            }
            let loc = point.lerp(b.center(), 0.18);
            let score = (cursor - loc).len().min(diagonal)
                - 0.55 * (self.pos - loc).len()
                - 0.33 * diagonal * self.corner_visits[Self::corner_index(c)] as f32
                + if c == self.web_corner && !rotate {
                    18.
                } else {
                    0.
                };
            if score > best.1 {
                best = (c, score);
            }
        }
        best.0
    }
    pub fn set_web_corner(&mut self, b: Bounds, selection: Option<Corner>, cursor: V) {
        self.web_auto = selection.is_none();
        self.web_corner =
            selection.unwrap_or_else(|| self.choose_corner(b, cursor, self.corner_planned));
        self.corner_planned = true;
        if self.species != Species::Jumping {
            self.build_here(b);
        }
    }
    pub fn rebuild(&mut self, b: Bounds) {
        if self.species == Species::Jumping {
            self.silk = 0.;
            return;
        }
        if self.web_auto {
            self.web_corner = self.choose_corner(b, self.prev_cursor, self.corner_planned);
        }
        self.corner_planned = true;
        self.build_here(b);
    }
    fn build_here(&mut self, b: Bounds) {
        if self.web_auto {
            let i = Self::corner_index(self.web_corner);
            self.corner_visits[i] = self.corner_visits[i].saturating_add(1);
            let min = *self.corner_visits.iter().min().unwrap_or(&0);
            for hits in &mut self.corner_visits {
                *hits = hits.saturating_sub(min);
            }
        }
        self.silk = 0.;
        self.web_enabled = true;
        self.web = self.threads.reset_corner(b, self.web_corner, self.species);
        self.attaching = 0.;
        self.knot_dwell = 0.;
        self.resume_weave = false;
        self.tether = None;
        self.tether_tension = 0.;
        self.swing_web_anchor = false;
        self.next_web = self.elapsed;
        self.target = self.threads.next_target().unwrap_or(self.web);
        if self.web_enabled {
            self.lift = 0.;
            self.crouch = 0.;
            self.set_mode(Mode::Returning);
        }
    }
    fn roam(&mut self, b: Bounds) {
        let appetite = self.care.hunger / 100.;
        let travel = match self.species {
            Species::Jumping => 36. + self.random() * 65.,
            Species::DarwinBark => 28. + self.random() * 54.,
            Species::Wolf => 90. + appetite * 115. + self.random() * 95.,
        } * self.size;
        let mut winner = (self.pos, f32::NEG_INFINITY);
        for step in [-1.15_f32, -0.55, 0., 0.55, 1.15, 2.25, std::f32::consts::PI] {
            let a = self.heading + step + (self.random() - 0.5) * 0.22;
            let q = b.clamp(
                self.pos + V::new(a.cos(), a.sin()) * travel,
                80. * self.size,
            );
            let novelty = self
                .visited
                .iter()
                .map(|p| (q - *p).len())
                .fold(400. * self.size, f32::min);
            let score = novelty / (self.size) + 0.40 * (q - self.pos).len() / self.size
                - 22. * step.abs()
                + self.random() * 9.;
            if score > winner.1 {
                winner = (q, score);
            }
        }
        self.visited[self.visited_index % 4] = self.pos;
        self.visited_index = (self.visited_index + 1) % 4;
        self.target = winner.0;
        self.set_mode(Mode::Wander);
    }
    fn flee(&mut self, cursor: V, b: Bounds) {
        let d = self.pos - cursor;
        let away = if d.len() < 0.1 {
            V::new(-1., 0.).rot(self.heading)
        } else {
            d.norm()
        };
        let mut best = b.clamp(self.pos + away * (145. * self.size), 80. * self.size);
        if (best - self.pos).len() < 32. * self.size {
            for a in [1.1, -1.1, 1.9, -1.9, std::f32::consts::PI] {
                let p = b.clamp(self.pos + away.rot(a) * (150. * self.size), 80. * self.size);
                if (p - cursor).len() > (best - cursor).len() {
                    best = p;
                }
            }
        }
        self.target = best;
        self.care.startled(0.3);
        self.vigilance = self.vigilance.max(0.7);
        self.habituation *= 0.5;
        self.curiosity *= 0.45;
        self.next_curiosity = self.elapsed + 18.;
        if let Some(ref mut prey) = self.food {
            prey.phase = 0.;
            prey.stage_age = 0.;
            if prey.grip.is_none() {
                prey.carried = false;
                prey.origin = prey.pos;
                prey.stage(HuntStage::Orient);
            }
        }
        self.tether = None;
        self.tether_tension = 0.;
        self.swing_web_anchor = false;
        self.crouch = 0.;
        self.set_mode(Mode::Flee);
        self.flee_after = self.elapsed + 1.8;
        self.curious_until = 0.;
    }
    fn launch(&mut self, b: Bounds) {
        let hunting = self.food.is_some_and(|f| f.stage == HuntStage::Pounce);
        self.jump_margin = if hunting { 12. } else { 80. * self.size };
        if hunting {
            if let Some(f) = self.food {
                let predicted = b.clamp(f.pos + f.velocity * 0.18, 6.);
                let v = (predicted - self.pos).norm();
                self.target = predicted - v * (15. * self.size);
            }
        }
        self.target = b.clamp(self.target, self.jump_margin);
        self.silk_anchor = self.pos;
        let delta = self.target - self.pos;
        self.jump_time = if self.species == Species::Jumping {
            0.24 + (delta.len() / 700.).min(0.13)
        } else {
            0.19
        };
        // Ground projection travels linearly during flight; vertical motion is a parabola.
        self.velocity = delta / self.jump_time;
        for i in 0..8 {
            self.takeoff[i] = self.legs[i].foot - self.pos;
        }
        self.set_mode(Mode::Pounce);
        self.crouch = 0.;
        self.land_start_lift = 0.;
    }
    fn flight(&mut self, b: Bounds) {
        let t = (self.mode_time / self.jump_time).clamp(0., 1.);
        self.lift = 4. * t * (1. - t);
        self.pos = b.clamp(self.silk_anchor.lerp(self.target, t), self.jump_margin);
        for i in 0..8 {
            let r = self.leg_rest(i);
            let j = i % 4;
            let reach = if self.species == Species::Jumping {
                [13., 4., -5., -13.][j]
            } else {
                [5., 2., -3., -5.][j]
            };
            let airborne = (V::new(r.x + reach * self.lift, r.y * (1. - 0.25 * self.lift)))
                .rot(self.heading)
                * self.size;
            let tuck = (1.75 * t).min(1.);
            let ease = tuck * tuck * (3. - 2. * tuck);
            let p = self.pos + self.takeoff[i].lerp(airborne, ease);
            self.legs[i] = Leg {
                foot: p,
                start: p,
                dest: p,
                progress: 1.,
            };
        }
        if t >= 1. {
            if let Some(mut prey) = self.food.filter(|f| f.stage == HuntStage::Pounce) {
                if self.prey_contact(prey.pos, 22. * self.size).is_some() {
                    prey.stage(HuntStage::Secure);
                    prey.velocity = V::default();
                } else {
                    prey.stage(HuntStage::Stalk);
                }
                self.food = Some(prey);
            }
            self.velocity = V::default();
            self.lift = 0.;
            self.crouch = 0.65;
            self.curious_until = 0.;
            self.flee_after = self.elapsed + 0.5;
            self.next_curiosity = self.elapsed + 11. + self.random() * 10.;
            self.set_mode(Mode::Land);
        }
    }
    /// One prey item may be present at a time. Care changes only after the spider reaches it and eats.
    pub fn offer_food_at(&mut self, b: Bounds, point: V) -> bool {
        if self.food.is_some()
            || self.elapsed < self.next_feed
            || self.care.hunger < 12.
            || !point.x.is_finite()
            || !point.y.is_finite()
        {
            return false;
        }
        let pos = b.clamp(point, 6.);
        let heading = self.random() * std::f32::consts::TAU;
        self.food = Some(Food {
            pos,
            phase: 0.,
            visible: true,
            velocity: V::default(),
            heading,
            kind: if self.species == Species::Wolf {
                PreyKind::Beetle
            } else {
                PreyKind::Fly
            },
            stage: HuntStage::Orient,
            stage_age: 0.,
            wrap_progress: 0.,
            origin: pos,
            grip: None,
            carried: false,
            change_after: self.elapsed + 0.7,
        });
        if !matches!(
            self.mode,
            Mode::Pounce | Mode::Swing | Mode::Land | Mode::Flee
        ) {
            self.knot_dwell = 0.;
            self.attaching = 0.;
            self.set_mode(Mode::Feed);
        }
        true
    }
    #[cfg(test)]
    #[allow(dead_code)] // Used by the integration-test module only.
    pub fn offer_food(&mut self, b: Bounds, cursor: V) -> bool {
        if self.food.is_some() || self.elapsed < self.next_feed || self.care.hunger < 12. {
            return false;
        }
        let center = if self.species == Species::DarwinBark && self.web_enabled {
            self.web
        } else {
            self.pos
        };
        let toward = (cursor - center).norm();
        let angle = self.random() * 1.8 - 0.9;
        let dir = if toward.len() > 0.1 {
            toward.rot(angle)
        } else {
            V::new(1., 0.).rot(self.heading + 0.8)
        };
        let range = if self.species == Species::DarwinBark && self.web_enabled {
            44.
        } else {
            83.
        };
        let mut pos = b.clamp(center + dir * (range * self.size), 30. * self.size);
        if (pos - self.pos).len() < 30. * self.size {
            pos = b.clamp(center - dir * (range * self.size), 30. * self.size);
        }
        self.offer_food_at(b, pos)
    }
    pub fn active_thread(&self) -> Option<(V, V)> {
        if self.web_enabled && self.mode == Mode::Weave {
            self.threads
                .last_attachment()
                .map(|a| (a, self.world(V::new(-13., 0.))))
        } else {
            None
        }
    }
    pub fn start_swing(&mut self, b: Bounds) -> bool {
        if matches!(
            self.mode,
            Mode::Pounce | Mode::Crouch | Mode::Land | Mode::Swing
        ) || self.food.is_some()
        {
            return false;
        }
        let guess = b.clamp(self.pos + V::new(33., -70.), 6.);
        let mut anchor = guess;
        let mut real = false;
        if self.web_enabled {
            for candidate in [
                guess,
                b.clamp(self.pos + V::new(-33., -70.), 6.),
                b.clamp(self.pos + V::new(0., -65.), 6.),
            ] {
                if let Some(a) = self
                    .threads
                    .nearest_anchor(candidate, 36.)
                    .or_else(|| self.threads.nearest_support(candidate, 36.))
                {
                    let r = self.pos - a;
                    if r.y > 22. && (36.0..=112.).contains(&r.len()) {
                        anchor = a;
                        real = true;
                        break;
                    }
                }
            }
        }
        if let Some(a) = self.threads.last_attachment() {
            let r = self.pos - a;
            if r.y > 35. && (45.0..110.0).contains(&r.len()) {
                anchor = a;
                real = self.threads.nearest_support(a, 6.).is_some();
            }
        }
        let r = self.pos - anchor;
        let length = r.len();
        if !(36.0..=115.0).contains(&length) || r.y <= 18. {
            return false;
        }
        // Angular state starts at exactly the current position, never at the computed landing point.
        self.swing_angle = r.x.atan2(r.y);
        self.swing_length = length;
        self.swing_omega = if self.swing_angle < 0. { 1.1 } else { -1.1 };
        self.tether = Some(anchor);
        self.swing_web_anchor = real;
        self.tether_tension = 0.5;
        for i in 0..8 {
            self.takeoff[i] = self.legs[i].foot - self.pos;
        }
        self.land_start_lift = 0.;
        self.velocity = V::default();
        self.crouch = 0.;
        self.set_mode(Mode::Swing);
        self.next_swing = self.elapsed + 180. + self.random() * 170.;
        true
    }
    fn finish_swing(&mut self) {
        self.tether = None;
        self.tether_tension = 0.;
        self.swing_web_anchor = false;
        self.land_start_lift = self.lift;
        self.crouch = 0.;
        self.set_mode(Mode::Land);
    }
    fn swing(&mut self, dt: f32, b: Bounds) {
        let Some(mut anchor) = self.tether else {
            self.finish_swing();
            return;
        };
        // If the actual thread support deflects under load, the anchor follows continuously.
        // A broken support releases the tether rather than holding the spider in empty air.
        if self.swing_web_anchor {
            if let Some(p) = self.threads.nearest_support(anchor, 14.) {
                anchor = anchor.lerp(p, (dt * 8.).min(1.));
                self.tether = Some(anchor);
            } else {
                self.finish_swing();
                return;
            }
        }
        // Integrate tangential gravity; the fixed-length radius enforces the tension constraint.
        let acceleration =
            -(520. / self.swing_length) * self.swing_angle.sin() - 0.52 * self.swing_omega;
        self.swing_omega += acceleration * dt;
        self.swing_angle += self.swing_omega * dt;
        // Radial acceleration (centripetal plus gravity projected along silk), normalized
        // against a moderately hard swing. Silk cannot push, so negative tension is slack.
        let radial = (520. * self.swing_angle.cos()
            + self.swing_length * self.swing_omega * self.swing_omega)
            .max(0.);
        self.tether_tension = (radial / 1200.).clamp(0., 1.);
        let raw =
            anchor + V::new(self.swing_angle.sin(), self.swing_angle.cos()) * self.swing_length;
        let candidate = b.clamp(raw, 12.);
        if (candidate - raw).len() > 0.1 || self.mode_time > 2.5 {
            self.finish_swing();
            return;
        }
        self.velocity = (candidate - self.pos) / dt;
        self.pos = candidate;
        // The spinneret stays on the anchor side. Pendulum velocity reversals cannot
        // flip the animal through 180 degrees; a small lag follows line direction.
        let rope = self.pos - anchor;
        let hanging_heading = rope.y.atan2(rope.x) + 0.14 * self.swing_omega.clamp(-1.7, 1.7);
        let turn = (angle_delta(self.heading, hanging_heading) * 4.8).clamp(-2.6, 2.6);
        self.angular_velocity += (turn - self.angular_velocity) * (1. - (-dt * 9.).exp());
        self.heading += self.angular_velocity * dt;
        let smooth = |x: f32| {
            let t = x.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let enter = smooth(self.mode_time / 0.36);
        let exit = smooth((self.mode_time - 1.95) / 0.55);
        let suspended = enter * (1. - exit);
        self.lift = (0.32 + 0.18 * self.swing_angle.abs()).min(0.7) * suspended;
        for i in 0..8 {
            let r = self.leg_rest(i);
            let lag = (self.mode_time * 4.0 + i as f32 * 0.57).sin();
            let hang = V::new(
                r.x * (1. - 0.18 * suspended) + lag * 2.0 * suspended,
                r.y * (1. - 0.24 * suspended) + side(i) * lag * 1.2 * suspended,
            );
            let foot = hang.rot(self.heading) * self.size;
            let p = self.pos + self.takeoff[i].lerp(foot, enter);
            self.legs[i] = Leg {
                foot: p,
                start: p,
                dest: p,
                progress: 1.,
            };
        }
    }
    fn prey_contact(&self, pos: V, radius: f32) -> Option<V> {
        let mouth = self.world(V::new(13., 0.));
        [mouth, self.legs[0].foot, self.legs[4].foot]
            .into_iter()
            .filter(|p| (*p - pos).len() <= radius)
            .min_by(|a, b| (*a - pos).len().total_cmp(&(*b - pos).len()))
    }
    fn prey_standoff(&self, p: V, b: Bounds, distance: f32) -> V {
        let delta = p - self.pos;
        let dir = if delta.len() > 4. * self.size {
            delta.norm()
        } else {
            (p - b.center()).norm()
        };
        let mut target = b.clamp(p - dir * (distance * self.size), 4.);
        if (target - p).len() < 8. * self.size {
            target = b.clamp(p + (b.center() - p).norm() * (distance * self.size), 4.);
        }
        target
    }
    fn update_prey(&mut self, dt: f32, b: Bounds) {
        let Some(mut f) = self.food else { return };
        f.stage_age += dt;
        if let Some(grip) = f.grip {
            if self.web_enabled {
                if let Some(p) = self.threads.prey_position(grip) {
                    f.velocity = (p - f.pos) / dt;
                    f.pos = p;
                    if f.stage == HuntStage::Snared && self.elapsed >= self.next_prey_pulse {
                        self.threads
                            .struggle_gripped(grip, self.elapsed * 17., 0.55);
                        self.next_prey_pulse = self.elapsed + 0.28;
                    }
                    self.food = Some(f);
                    return;
                }
            }
            self.threads.release_prey(grip);
            f.grip = None;
            f.origin = f.pos;
            f.wrap_progress = 0.;
            f.stage(HuntStage::Orient);
        }
        if f.carried && matches!(f.stage, HuntStage::Carry | HuntStage::Feed) {
            let mouth = self.world(V::new(13., 0.));
            let before = f.pos;
            f.pos = b.clamp(mouth, 4.);
            f.velocity = (f.pos - before) / dt;
            f.heading = self.heading;
        } else if matches!(
            f.stage,
            HuntStage::Orient | HuntStage::Stalk | HuntStage::Chase | HuntStage::Pounce
        ) {
            let old = f.pos;
            // A click places a real virtual insect exactly there; subsequent motion
            // remains in a compact patch rather than running away across the desktop.
            if self.elapsed >= f.change_after {
                f.heading += (self.random() - 0.5) * 2.4;
                f.change_after = self.elapsed + 0.45 + self.random() * 0.65;
            }
            let radial = f.pos - f.origin;
            let radius = 10.;
            if radial.len() > radius * 0.72 {
                let desired = (f.origin - f.pos).y.atan2((f.origin - f.pos).x);
                f.heading += angle_delta(f.heading, desired).clamp(-dt * 7., dt * 7.);
            }
            let speed = match f.kind {
                PreyKind::Beetle => 14.,
                PreyKind::Fly => 25.,
            };
            let flutter = 0.68 + 0.32 * (f.stage_age * 13.0).sin().abs();
            let desired = V::new(f.heading.cos(), f.heading.sin()) * (speed * flutter);
            f.velocity = f.velocity.lerp(desired, 1. - (-dt * 8.).exp());
            let mut next = f.pos + f.velocity * dt;
            let out = next - f.origin;
            if out.len() > radius {
                next = f.origin + out.norm() * radius;
            }
            f.pos = b.clamp(next, 6.);
            f.velocity = (f.pos - old) / dt;
            if self.species == Species::DarwinBark && self.web_enabled {
                let direct = self.threads.nearest_capture(old, 6.).is_some() && f.stage_age < 0.08;
                let hit = if direct {
                    self.threads.prey_impact(old, old)
                } else {
                    self.threads.prey_impact(old, f.pos)
                };
                if let Some(grip) = hit {
                    f.grip = Some(grip);
                    f.stage(HuntStage::Snared);
                    if let Some(p) = self.threads.prey_position(grip) {
                        f.pos = p;
                    }
                    f.velocity = V::default();
                    self.next_prey_pulse = self.elapsed;
                }
            }
        } else {
            f.velocity = V::default();
        }
        self.food = Some(f);
    }
    fn feed(&mut self, dt: f32, b: Bounds) {
        let Some(mut f) = self.food else {
            self.pause();
            return;
        };
        let d = (f.pos - self.pos).len() / self.size;
        let angle = (f.pos - self.pos).y.atan2((f.pos - self.pos).x);
        let facing = angle_delta(self.heading, angle).abs() < 0.75;
        let at_mouth = d < 25. && d > 4. && facing;
        let contact = self.prey_contact(f.pos, 18.);
        let darwin = self.species == Species::DarwinBark;
        match f.stage {
            HuntStage::Orient => {
                self.target = self.pos;
                let delay = if self.species == Species::Wolf {
                    0.48
                } else if darwin {
                    0.38
                } else {
                    0.45
                };
                if f.stage_age > delay {
                    f.stage(if self.species == Species::Jumping {
                        HuntStage::Stalk
                    } else {
                        HuntStage::Chase
                    });
                }
            }
            HuntStage::Stalk => {
                self.target = self.prey_standoff(f.pos, b, 65.);
                if d < 25. && d > 4. && facing && contact.is_some() {
                    f.stage(HuntStage::Secure);
                } else if (24.0..112.0).contains(&d) && facing && f.stage_age > 0.32 {
                    f.stage(HuntStage::Pounce);
                    self.target = self.prey_standoff(f.pos, b, 16.);
                    self.set_mode(Mode::Crouch);
                } else if d <= 4. {
                    self.target = self.prey_standoff(f.pos, b, 18.);
                }
            }
            HuntStage::Pounce => {
                // interrupted crouch/failed landing retries assessment
                f.stage(HuntStage::Stalk);
            }
            HuntStage::Chase | HuntStage::Snared => {
                if f.stage == HuntStage::Snared {
                    if self
                        .threads
                        .prey_signal()
                        .is_some_and(|(p, e)| e > 0.05 && (p - f.pos).len() < 18.)
                    {
                        self.curiosity = self.curiosity.max(0.58);
                    }
                    if f.stage_age < 0.30 {
                        self.target = self.pos;
                        self.food = Some(f);
                        return;
                    }
                }
                self.target = self.prey_standoff(f.pos, b, 18.);
                if darwin && f.grip.is_some() && d > 48. {
                    let approach = self.pos + (self.target - self.pos).norm() * (25. * self.size);
                    if let Some(p) = self.threads.nearest_support(approach, 12.) {
                        self.target = b.clamp(p, 4.);
                    }
                }
                if at_mouth {
                    let secure = if let Some(grip) = f.grip {
                        contact.is_some_and(|p| self.threads.secure_prey(grip, p))
                    } else {
                        contact.is_some() || d < 21.
                    };
                    if secure {
                        f.stage(HuntStage::Secure);
                        f.velocity = V::default();
                        self.target = self.pos;
                    }
                }
            }
            HuntStage::Secure => {
                self.target = self.pos;
                if !at_mouth {
                    self.target = self.prey_standoff(f.pos, b, 18.);
                    f.stage_age = 0.;
                } else if f.stage_age > 0.43 {
                    f.stage(if darwin && f.grip.is_some() {
                        HuntStage::Wrap
                    } else {
                        HuntStage::Feed
                    });
                }
            }
            HuntStage::Wrap => {
                self.target = self.pos;
                if at_mouth && contact.is_some() {
                    f.wrap_progress = (f.wrap_progress + dt / 1.35).min(1.);
                    if f.wrap_progress >= 1. {
                        if let Some(grip) = f.grip.take() {
                            self.threads.release_prey(grip);
                        }
                        f.carried = true;
                        f.stage(HuntStage::Carry);
                    }
                } else {
                    self.target = self.prey_standoff(f.pos, b, 17.);
                }
            }
            HuntStage::Carry => {
                self.target = self.web;
                if (self.pos - self.web).len() < 9. * self.size {
                    self.target = self.pos;
                    f.stage(HuntStage::Feed);
                } else {
                    let approach = self.pos + (self.web - self.pos).norm() * (25. * self.size);
                    if let Some(p) = self.threads.nearest_support(approach, 12.) {
                        self.target = b.clamp(p, 4.);
                    }
                }
            }
            HuntStage::Feed => {
                self.target = self.pos;
                if f.carried || at_mouth {
                    f.phase = (f.phase + dt / 2.5).min(1.);
                    self.crouch = 0.36 + (self.elapsed * 8.).sin() * 0.08;
                    if f.phase >= 1. {
                        if let Some(grip) = f.grip.take() {
                            self.threads.release_prey(grip);
                        }
                        self.food = None;
                        self.care.fed();
                        self.energy = (self.energy + 0.29).min(1.);
                        self.groom_need = 1.;
                        self.post_meal_until = self.elapsed + 6. + self.random() * 6.;
                        self.next_feed = self.elapsed + 5.;
                        self.crouch = 0.;
                        self.set_mode(Mode::Groom);
                        return;
                    }
                } else {
                    f.phase = 0.;
                    self.target = self.prey_standoff(f.pos, b, 18.);
                }
            }
        }
        self.food = Some(f);
    }
    fn update_gesture(&mut self, dt: f32, cursor: V, velocity: V) -> bool {
        let rel = cursor - self.pos;
        let d = rel.len() / self.size;
        let speed = velocity.len() / self.size;
        let alignment = velocity.norm().x * rel.norm().x + velocity.norm().y * rel.norm().y;
        self.gesture_strength = (self.gesture_strength - dt * 0.9).max(0.);
        if self.gesture_strength <= 0. {
            self.gesture = Gesture::None;
            self.touch_point = None;
        }
        if !self.tease {
            self.brush_contact = 0.;
            self.play_contact = 0.;
            return false;
        }
        let gentle =
            (20.0..65.0).contains(&d) && (12.0..155.0).contains(&speed) && alignment.abs() < 0.84;
        let play =
            (65.0..165.0).contains(&d) && (12.0..115.0).contains(&speed) && alignment < -0.52;
        if gentle {
            self.brush_contact = (self.brush_contact + dt).min(0.8);
        } else {
            self.brush_contact = (self.brush_contact - dt * 1.3).max(0.);
        }
        if play {
            self.play_contact = (self.play_contact + dt).min(0.8);
        } else {
            self.play_contact = (self.play_contact - dt * 1.3).max(0.);
        }
        if self.elapsed >= self.next_gesture && self.vigilance < 0.68 {
            if self.brush_contact > 0.24 {
                self.gesture = Gesture::Brush;
                self.gesture_strength = 0.9;
                self.touch_point = Some(cursor);
                self.next_gesture = self.elapsed + 2.7;
                self.brush_contact = 0.;
                self.care.calm(0.18);
                self.care.trust = (self.care.trust + 0.12 * (1. - self.habituation)).min(100.);
                if self.food.is_none()
                    && matches!(self.mode, Mode::Rest | Mode::Wander | Mode::Watch)
                {
                    self.start_watch(cursor, false);
                    self.scan_remaining = 0;
                }
            } else if self.play_contact > 0.28 && self.energy > 0.4 {
                self.gesture = Gesture::Play;
                self.gesture_strength = 0.85;
                self.touch_point = Some(cursor);
                self.next_gesture = self.elapsed + 4.;
                self.play_contact = 0.;
                self.curiosity = self.curiosity.max(0.7);
                if self.food.is_none()
                    && self.species != Species::DarwinBark
                    && matches!(self.mode, Mode::Rest | Mode::Watch | Mode::Wander)
                {
                    self.target = self.pos + rel.norm() * (20. * self.size);
                    self.probe_point = cursor;
                    self.probe_self = false;
                    self.probe_wait = 0.;
                    self.curious_until = 0.;
                    self.set_mode(Mode::Probe);
                }
            }
        }
        gentle || self.gesture == Gesture::Brush && d > 18. && speed < 180.
    }
    fn weave_stance(&self, b: Bounds, knot: V) -> V {
        if self.species == Species::DarwinBark {
            b.clamp(knot, 22. * self.size)
        } else {
            b.clamp(knot, 4.)
        }
    }
    fn weave_contact(&self, knot: V) -> Option<V> {
        if self.edge_knot.is_none() {
            return ((self.pos - knot).len() <= 7.8).then_some(self.pos);
        }
        let spinner = self.world(V::new(-13., 0.));
        if (spinner - knot).len() <= 7.8 {
            return Some(spinner);
        }
        [3usize, 7, 0, 4]
            .into_iter()
            .filter(|i| self.legs[*i].progress >= 1.)
            .map(|i| self.legs[i].foot)
            .filter(|p| (*p - knot).len() <= 7.8)
            .min_by(|a, b| (*a - knot).len().total_cmp(&(*b - knot).len()))
    }
    // Actual web construction visits attachment sites supplied by WebPhysics.
    pub fn tick(&mut self, dt: f32, cursor: V, b: Bounds) {
        let dt = dt.clamp(0.001, 0.06);
        self.elapsed += dt;
        self.mode_time += dt;
        let delta = cursor - self.pos;
        let d = delta.len() / self.size;
        let pointer_velocity = (cursor - self.prev_cursor) / dt;
        let motion = pointer_velocity.len();
        self.prev_cursor = cursor;
        self.cursor_speed += (motion.min(2500.) - self.cursor_speed) * (1. - (-16. * dt).exp());
        self.care.tick(dt, d, self.cursor_speed);
        self.update_drives(dt, cursor, d);
        let gentle = self.update_gesture(dt, cursor, pointer_velocity);
        self.update_prey(dt, b);
        if self.web_enabled {
            let load = if self.mode == Mode::Swing && self.swing_web_anchor {
                self.tether
                    .map(|p| (p, (0.38 + self.tether_tension * 0.54).min(1.)))
            } else if self.species == Species::DarwinBark
                && matches!(
                    self.mode,
                    Mode::Weave | Mode::Hub | Mode::Returning | Mode::Probe | Mode::Feed
                )
            {
                let hanging = matches!(self.mode, Mode::Hub | Mode::Probe);
                let w = if hanging {
                    (0.48 + 0.22 * self.size).clamp(0.5, 0.93)
                } else {
                    (0.38 + 0.14 * self.size - 0.08 * (self.velocity.len() / 130.).min(1.))
                        .clamp(0.35, 0.65)
                };
                // Solver locates nearest physical support itself; no duplicate spatial query.
                Some((self.pos, w))
            } else {
                None
            };
            self.threads.set_spider_load(load);
            self.threads.tick(dt, cursor);
            if self.species == Species::DarwinBark && self.threads.complete() {
                self.web = self.threads.hub();
            }
        }
        if self.mode == Mode::Swing {
            self.swing(dt, b);
            return;
        }
        if d > 210. {
            self.quiet += dt;
        } else {
            self.quiet = 0.;
        }
        if self.mode == Mode::Pounce {
            self.flight(b);
            return;
        }
        let darwin = self.species == Species::DarwinBark;
        let jumping = self.species == Species::Jumping;
        if !self.web_enabled && matches!(self.mode, Mode::Weave | Mode::Hub | Mode::Returning) {
            self.pause();
        }
        let novelty = (cursor - self.last_interest).len() / self.size;
        if self.tease
            && !darwin
            && self.elapsed >= self.next_curiosity
            && self.elapsed >= self.post_meal_until
            && d > 48.
            && d < 270.
            && self.cursor_speed < 160.
            && self.energy > 0.35
            && self.vigilance < 0.42
            && (novelty > 88. && self.habituation < 0.91
                || self.habituation < 0.35 && self.curiosity > 0.48)
        {
            let trust = self.care.trust / 100.;
            self.curious_until = self.elapsed + 3.0 + trust * 2. + self.random();
            self.next_curiosity = self.elapsed + 17. + self.habituation * 20. + self.random() * 10.;
            self.last_interest = cursor;
        }
        let trust = (self.care.trust / 100.).clamp(0., 1.);
        let building =
            darwin && self.web_enabled && matches!(self.mode, Mode::Weave | Mode::Returning);
        let feeding = self.food.is_some()
            && matches!(
                self.mode,
                Mode::Feed | Mode::Rest | Mode::Hub | Mode::Returning | Mode::Weave | Mode::Crouch
            );
        let threat = if feeding {
            d < 75. && self.cursor_speed > 580.
        } else if building {
            self.elapsed >= self.next_weave_alarm && d < 57. && self.cursor_speed > 480.
        } else {
            (!gentle && d < 48. - trust * 22.)
                || (d < 153. - trust * 53. && self.cursor_speed > 385. + trust * 260.)
        };
        if threat && self.elapsed >= self.flee_after && self.mode != Mode::Flee {
            if self.elapsed >= self.scare_gesture_after {
                self.gesture = Gesture::Scare;
                self.gesture_strength = 1.;
                self.touch_point = None;
                self.scare_gesture_after = self.elapsed + 3.2;
                self.next_gesture = self.elapsed + 3.2;
            }
            let inspect = jumping
                && !feeding
                && !building
                && (48.0..125.0).contains(&d)
                && self.cursor_speed < 850.
                && self.vigilance < 0.8;
            if inspect && !(self.mode == Mode::Watch && self.watch_alert) {
                self.start_watch(cursor, true);
            } else if !(self.mode == Mode::Watch
                && self.watch_alert
                && self.elapsed < self.alarm_until
                && d > 45.0)
            {
                // A badly startled, unfamiliar ground hunter may bluff once rather than flee.
                // Far more often it backs away. This is only an onscreen animation.
                let bluff = self.tease
                    && !darwin
                    && trust < 0.25
                    && self.habituation < 0.3
                    && self.energy > 0.5
                    && (65.0..115.0).contains(&d)
                    && self.cursor_speed > 630.
                    && self.food.is_none()
                    && self.elapsed >= self.next_defense
                    && self.random() < 0.22;
                if bluff {
                    self.next_defense = self.elapsed + 40.;
                    self.flee_after = self.elapsed + 2.;
                    self.curious_until = 0.;
                    self.care.startled(0.45);
                    self.target =
                        b.clamp(cursor - delta.norm() * (43. * self.size), 80. * self.size);
                    self.set_mode(Mode::Crouch);
                } else {
                    if building {
                        self.resume_weave = true;
                        self.attaching = 0.;
                        self.knot_dwell = 0.;
                        self.next_weave_alarm = self.elapsed + 9.;
                    }
                    self.flee(cursor, b);
                }
            }
        }
        if self.food.is_some() && !matches!(self.mode, Mode::Flee | Mode::Land | Mode::Crouch) {
            if self.mode != Mode::Feed {
                self.knot_dwell = 0.;
                self.attaching = 0.;
            }
            self.set_mode(Mode::Feed);
        } else if self.food.is_none()
            && self.mode == Mode::Rest
            && self.elapsed >= self.next_swing
            && jumping
            && d > 180.
            && self.quiet > 8.
            && self.energy > 0.72
            && self.vigilance < 0.22
        {
            self.next_swing = self.elapsed + 90.;
            if self.start_swing(b) {
                return;
            }
        }
        self.edge_knot = if darwin && matches!(self.mode, Mode::Weave | Mode::Returning) {
            self.threads
                .next_target()
                .filter(|p| (self.weave_stance(b, *p) - *p).len() > 0.5)
        } else {
            None
        };
        match self.mode {
            Mode::Feed => self.feed(dt, b),
            Mode::Land => {
                let t = (self.mode_time / 0.24).clamp(0., 1.);
                let smooth = t * t * (3. - 2. * t);
                self.lift = self.land_start_lift * (1. - smooth);
                self.crouch = if self.land_start_lift > 0. {
                    0.55 * (std::f32::consts::PI * t).sin().max(0.)
                } else {
                    (0.65 * (1. - t)).max(0.)
                };
                if t >= 1. {
                    self.lift = 0.;
                    self.land_start_lift = 0.;
                    self.pause();
                }
            }
            Mode::Crouch => {
                let prestep = if jumping { 0.22 } else { 0.12 };
                self.crouch = (self.mode_time / prestep).min(1.);
                if self.mode_time >= prestep {
                    self.launch(b);
                    return;
                }
            }
            Mode::Flee => {
                if self.mode_time > 1.0 || (self.target - self.pos).len() < 6. * self.size {
                    if self.resume_weave && self.web_enabled && !self.threads.complete() {
                        self.resume_weave = false;
                        self.set_mode(Mode::Weave);
                        self.target = self.threads.next_target().unwrap_or(self.web);
                    } else {
                        self.resume_weave = false;
                        if jumping && self.food.is_none() {
                            self.start_watch(cursor, true);
                        } else {
                            self.pause();
                        }
                    }
                }
            }
            Mode::Returning => {
                let arrival = if self.threads.complete() {
                    self.web
                } else {
                    self.threads.next_target().unwrap_or(self.web)
                };
                let stance = self.weave_stance(b, arrival);
                self.target = stance;
                if (self.pos - stance).len() < 5. * self.size {
                    if self.threads.next_target().is_none() && self.threads.has_damage() {
                        self.threads.begin_repair();
                        self.silk = self.threads.progress();
                    }
                    if self.threads.complete() {
                        self.set_mode(Mode::Hub);
                    } else {
                        self.set_mode(Mode::Weave);
                    }
                    self.target = stance;
                }
            }
            Mode::Weave => {
                // Stop, touch the actual knot and hold while paying out silk. No timed progress.
                if let Some(target) = self.threads.next_target() {
                    self.target = self.weave_stance(b, target);
                    if let Some(contact) = self
                        .weave_contact(target)
                        .filter(|_| (self.pos - self.target).len() < 6. * self.size)
                    {
                        self.knot_dwell += dt;
                        let dwell = if darwin {
                            0.20 + 0.12 * (self.threads.progress() * 41.).sin().abs()
                        } else {
                            0.13
                        };
                        self.attaching = (self.knot_dwell / dwell).min(1.);
                        if self.knot_dwell >= dwell {
                            if self.threads.advance_at(contact) {
                                self.silk = self.threads.progress();
                            }
                            self.knot_dwell = 0.;
                            self.attaching = 0.;
                            if let Some(next) = self.threads.next_target() {
                                self.target = self.weave_stance(b, next);
                            }
                        }
                    } else {
                        self.knot_dwell = 0.;
                        self.attaching = 0.;
                    }
                }
                if self.threads.next_target().is_none() && self.threads.has_damage() {
                    self.threads.begin_repair();
                    self.silk = self.threads.progress();
                }
                if self.threads.complete() {
                    self.silk = 1.;
                    self.next_web = f32::MAX;
                    if darwin {
                        self.target = self.web;
                        self.set_mode(Mode::Returning);
                    } else {
                        self.pause();
                    }
                }
            }
            Mode::Hub => {
                self.web = self.threads.hub();
                if self.threads.has_damage() {
                    self.threads.begin_repair();
                    self.silk = self.threads.progress();
                    self.set_mode(Mode::Weave);
                    return;
                }
                let contact = self.threads.disturbance();
                let sensed = contact.map_or(cursor, |(p, _)| p);
                let from_hub = sensed - self.web;
                let reach = from_hub.len() / self.size;
                let real_touch = contact.is_some_and(|(_, energy)| energy > 0.09);
                let nearby_motion = (25.0..115.0).contains(&reach)
                    && self.cursor_speed > 30.
                    && self.cursor_speed < 430.;
                // Locate the actual silk disturbance, even if the pointer has already left it.
                if self.tease
                    && (real_touch && reach > 10. || nearby_motion)
                    && self.elapsed >= self.vib_until
                {
                    self.begin_probe(b, sensed, false);
                    self.vib_until = self.elapsed + 5. + self.random() * 4.;
                } else if self.elapsed >= self.monitor_after
                    && self.energy > 0.35
                    && self.vigilance < 0.48
                {
                    let a = self.heading
                        + (if self.random() > 0.5 { 1. } else { -1. })
                            * (0.25 + self.random() * 0.9);
                    let guess = self.web + V::new(a.cos(), a.sin()) * (24. * self.size);
                    self.monitor_after = self.elapsed + 14. + self.random() * 18.;
                    if let Some(p) = self.threads.nearest_support(guess, 19. * self.size) {
                        self.begin_probe(b, p, true);
                    } else {
                        self.target = self.web;
                    }
                } else {
                    self.target = self.web;
                }
            }
            _ => {
                let can_hunt = !darwin
                    && self.tease
                    && self.elapsed < self.curious_until
                    && self.elapsed >= self.post_meal_until
                    && self.energy > 0.28
                    && self.vigilance < 0.56
                    && self.habituation < 0.86
                    && !self.watch_alert
                    && self.mode != Mode::Groom
                    && self.cursor_speed < 115. + trust * 100.
                    && d < if self.mode == Mode::Stalk {
                        320.
                    } else if jumping {
                        270.
                    } else {
                        205.
                    };
                if can_hunt {
                    self.set_mode(Mode::Stalk);
                    self.target = b.clamp(
                        cursor - delta.norm() * (if jumping { 72. } else { 51. } * self.size),
                        80. * self.size,
                    );
                    if (trust < 0.82 || self.care.hunger > 75.)
                        && d < if jumping { 129. } else { 85. }
                        && self.mode_time > if jumping { 0.48 } else { 0.43 }
                    {
                        self.target = b.clamp(
                            cursor - delta.norm() * (if jumping { 23. } else { 33. } * self.size),
                            80. * self.size,
                        );
                        self.set_mode(Mode::Crouch);
                    }
                } else if self.web_enabled
                    && !jumping
                    && (darwin
                        && !matches!(self.mode, Mode::Probe | Mode::Groom | Mode::Watch)
                        && self.elapsed >= self.post_meal_until
                        || !darwin
                            && (self.silk < 1. && self.elapsed >= self.next_web
                                || self.threads.has_damage())
                            && self.quiet > 3.)
                {
                    if darwin && self.threads.progress() > 0. && !self.threads.complete() {
                        self.target = self.threads.next_target().unwrap_or(self.web);
                        self.set_mode(Mode::Weave);
                    } else {
                        self.target = self.web;
                        self.set_mode(Mode::Returning);
                    }
                } else {
                    match self.mode {
                        Mode::Stalk => self.pause(),
                        Mode::Probe => {
                            let reached = (self.target - self.pos).len() < 8. * self.size;
                            if reached || self.probe_self {
                                self.probe_wait += dt;
                            }
                            if darwin && self.web_enabled {
                                if self.probe_wait > 0.28 && !self.probe_tapped {
                                    if let Some(point) = self.local_probe_contact(self.probe_point)
                                    {
                                        self.probe_tapped = self.threads.self_probe(point);
                                    }
                                }
                                if self.probe_wait > 0.82 || self.mode_time > 2.1 {
                                    self.target = self.web;
                                    self.set_mode(Mode::Returning);
                                }
                            } else if self.probe_wait > 0.42 || self.mode_time > 1.6 {
                                self.pause();
                            }
                        }
                        Mode::Rest if self.mode_time > self.idle_time => {
                            if self.energy < 0.38
                                || self.vigilance > 0.64
                                || self.elapsed < self.post_meal_until
                            {
                                self.pause();
                            } else if self.groom_need > 0.45 {
                                self.target = self.pos;
                                self.set_mode(Mode::Groom);
                            } else if jumping || self.vigilance > 0.26 {
                                self.start_watch(cursor, false);
                            } else if self.care.hunger > 35. || self.random() < 0.58 {
                                self.roam(b);
                            } else {
                                self.pause();
                            }
                        }
                        Mode::Watch if self.elapsed >= self.scan_until => {
                            if self.scan_remaining > 0 {
                                let sign = if angle_delta(self.scan_heading, self.scan_goal) > 0. {
                                    -1.
                                } else {
                                    1.
                                };
                                self.scan_goal =
                                    self.scan_heading + sign * (0.5 + self.random() * 0.65);
                                self.scan_remaining -= 1;
                                self.scan_until = self.elapsed + 0.65 + self.random() * 0.85;
                            } else if self.watch_alert
                                || self.vigilance > 0.45
                                || self.energy < 0.45
                            {
                                self.watch_alert = false;
                                self.pause();
                            } else if jumping {
                                if self.curiosity > 0.24 || self.random() < 0.76 {
                                    let a = self.heading + (self.random() - 0.5) * 0.35;
                                    self.target = b.clamp(
                                        self.pos
                                            + V::new(a.cos(), a.sin())
                                                * (28. + self.random() * 40.)
                                                * self.size,
                                        80. * self.size,
                                    );
                                    self.probe_self = false;
                                    self.probe_wait = 0.;
                                    self.set_mode(Mode::Probe);
                                } else {
                                    self.pause();
                                }
                            } else {
                                self.roam(b);
                            }
                        }
                        Mode::Groom if self.mode_time > 2.1 => {
                            self.groom_need = 0.05;
                            self.pause();
                        }
                        Mode::Wander
                            if (self.target - self.pos).len() < 6. * self.size
                                || self.energy < 0.27
                                || jumping && self.mode_time > 2.1 =>
                        {
                            if jumping && self.energy > 0.46 && self.vigilance < 0.35 {
                                self.start_watch(cursor, false);
                            } else {
                                self.pause();
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        let speed = match self.mode {
            Mode::Stalk => {
                if jumping {
                    if self.mode_time < 0.18 {
                        0.
                    } else {
                        44.
                    }
                } else {
                    33.
                }
            }
            Mode::Flee => {
                if darwin {
                    108.
                } else if jumping {
                    128.
                } else {
                    160.
                }
            }
            Mode::Returning => 64.,
            Mode::Weave => {
                if self.knot_dwell > 0. {
                    if darwin && (self.target - self.pos).len() > 3.5 {
                        16.
                    } else {
                        0.
                    }
                } else if darwin {
                    85.
                } else {
                    72.
                }
            }
            Mode::Feed => match self.food.map(|f| f.stage) {
                Some(HuntStage::Orient | HuntStage::Pounce) => 0.,
                Some(HuntStage::Stalk) => {
                    if jumping {
                        54.
                    } else {
                        37.
                    }
                }
                Some(HuntStage::Chase) => {
                    if darwin {
                        64.
                    } else {
                        92.
                    }
                }
                Some(HuntStage::Snared) => 62.,
                Some(HuntStage::Carry) => 51.,
                Some(HuntStage::Secure | HuntStage::Wrap | HuntStage::Feed)
                    if (self.target - self.pos).len() > 3. =>
                {
                    38.
                }
                Some(HuntStage::Secure | HuntStage::Wrap | HuntStage::Feed) => 0.,
                None => 0.,
            },
            Mode::Hub => 26.,
            Mode::Wander => {
                if jumping {
                    48.
                } else if darwin {
                    24.
                } else {
                    50.
                }
            }
            Mode::Probe => 34.,
            _ => 0.,
        } * self.size;
        let to = self.target - self.pos;
        let bearing = to.y.atan2(to.x);
        let corner = if to.len() > 2. {
            angle_delta(self.heading, bearing).abs()
        } else {
            0.
        };
        // Slow before sharp turns and accelerate naturally into the new stride. A soft
        // stride modulation avoids mechanical constant-speed sliding.
        let stride_wave =
            if jumping && matches!(self.mode, Mode::Wander | Mode::Stalk | Mode::Probe) {
                // Salticids scan and take compact bouts of steps rather than a ground hunter's even trot.
                0.92 + 0.19 * (self.mode_time * 15.).sin() + 0.08 * (self.gait * 1.3).sin()
            } else if !jumping && !darwin && matches!(self.mode, Mode::Wander | Mode::Flee) {
                1. + 0.11 * (self.gait * 1.85 + 0.6).sin() + 0.025 * (self.elapsed * 2.1).sin()
            } else {
                1. + 0.07 * (self.gait * 1.3 + 0.6).sin() + 0.05 * (self.elapsed * 2.1).sin()
            };
        let turn_slow = if speed > 0. {
            0.51 + 0.49 * (corner * 0.5).cos().max(0.)
        } else {
            1.
        };
        let desired = to.norm() * ((speed * stride_wave * turn_slow).min(to.len() * 6.));
        let k = 1. - (-dt * if speed == 0. { 17. } else { 7.4 }).exp();
        self.velocity = self.velocity.lerp(desired, k);
        let old_h = self.heading;
        let face = match self.mode {
            Mode::Returning | Mode::Weave
                if self.edge_knot.is_some() && to.len() < 28. * self.size =>
            {
                self.edge_knot.map(|k| {
                    let v = self.target - k;
                    v.y.atan2(v.x)
                })
            }
            Mode::Watch => Some(self.scan_goal),
            Mode::Probe if darwin => {
                let v = self.probe_point - self.pos;
                Some(v.y.atan2(v.x))
            }
            Mode::Hub | Mode::Land => None,
            Mode::Crouch => Some(bearing),
            Mode::Stalk => Some(delta.y.atan2(delta.x)),
            Mode::Feed => self.food.map(|f| {
                let v = if f.stage == HuntStage::Carry {
                    self.target - self.pos
                } else {
                    f.pos - self.pos
                };
                v.y.atan2(v.x)
            }),
            _ if to.len() > 8. && speed > 0. => Some(bearing),
            _ if self.velocity.len() > 4. => Some(self.velocity.y.atan2(self.velocity.x)),
            _ => None,
        };
        if let Some(a) = face {
            let limit = if jumping {
                7.5
            } else if darwin {
                4.2
            } else {
                5.6
            };
            let turn = (angle_delta(self.heading, a) * 8.).clamp(-limit, limit);
            self.angular_velocity += (turn - self.angular_velocity) * (1. - (-dt * 14.).exp());
            self.heading += self.angular_velocity * dt;
        } else {
            self.angular_velocity *= (-dt * 11.).exp();
            self.heading += self.angular_velocity * dt;
        }
        let edge_pad = (self.pos.x - b.left)
            .min(b.right - self.pos.x)
            .min(self.pos.y - b.top)
            .min(b.bottom - self.pos.y)
            .max(0.);
        let margin = if darwin && matches!(self.mode, Mode::Weave | Mode::Returning) {
            (22. * self.size).min(edge_pad + 18. * dt)
        } else if matches!(
            self.mode,
            Mode::Weave | Mode::Feed | Mode::Returning | Mode::Hub
        ) {
            4.
        } else {
            (80. * self.size).min(edge_pad + 18. * dt)
        };
        let next = b.clamp(self.pos + self.velocity * dt, margin);
        let intended_velocity = self.velocity;
        let (next, new_h) = self.supported_pose(self.pos, old_h, next, self.heading);
        self.heading = new_h;
        self.velocity = (next - self.pos) / dt;
        self.pos = next;
        self.gait = (self.gait
            + ((self.velocity.len() / self.size) * dt
                + angle_delta(old_h, self.heading).abs() * 20.)
                * 0.16)
            .rem_euclid(std::f32::consts::TAU);
        self.body_sway =
            0.5 * (self.gait * 1.2).sin() * (self.velocity.len() / (70. * self.size)).min(1.);
        self.step_feet(dt, intended_velocity);
    }
    fn foot_goal(&self, i: usize) -> V {
        let mut r = self.leg_rest(i);
        if (self.mode == Mode::Groom
            || self.mode == Mode::Feed && self.food.is_some_and(|f| f.phase > 0.))
            && (i == 0 || i == 4)
        {
            // Deliberate alternating cleaning strokes with a contact pause.
            let cycle = self.mode_time / 0.52;
            let active = cycle.floor() as usize % 2 == i / 4;
            if active {
                let t = cycle.fract();
                let beat = if t < 0.30 {
                    t / 0.30
                } else if t < 0.60 {
                    1.
                } else {
                    (1. - t) / 0.40
                };
                let e = beat * beat * (3. - 2. * beat);
                r = r.lerp(V::new(15., 4. * side(i)), 0.82 * e);
            }
        }
        if self.mode == Mode::Weave && self.attaching > 0. && (i.is_multiple_of(4) || i % 4 == 3) {
            let t = (self.attaching * std::f32::consts::PI).sin().abs();
            let target = if i % 4 == 3 {
                V::new(-14., side(i) * 7.)
            } else {
                V::new(19., side(i) * 6.)
            };
            r = r.lerp(target, 0.45 * t);
        }
        if self.mode == Mode::Probe && i.is_multiple_of(4) {
            if self.species == Species::DarwinBark && self.probe_wait < 0.7 {
                let v = (self.probe_point - self.pos).rot(-self.heading) / self.size;
                let t = (self.probe_wait / 0.3).clamp(0., 1.);
                if side(i) * v.y > 0. {
                    r = r.lerp(
                        v,
                        0.35 * t * (1. - (self.probe_wait - 0.4).max(0.) / 0.3).max(0.),
                    );
                }
            } else {
                let t = (self.mode_time / 0.48).fract();
                r.x += 4. * (std::f32::consts::PI * t).sin();
            }
        }
        if self.mode == Mode::Rest && (self.energy < 0.4 || self.elapsed < self.post_meal_until) {
            r = r.lerp(self.leg_base(i) + V::new(0., side(i) * 14.), 0.12);
        }
        if self.mode == Mode::Crouch && i % 4 >= 2 {
            r = r.lerp(
                self.leg_base(i) + V::new(-9., side(i) * 12.),
                self.crouch * 0.38,
            );
        }
        if self.gesture == Gesture::Brush
            && self.gesture_strength > 0.
            && !matches!(self.mode, Mode::Pounce | Mode::Swing)
        {
            if let Some(p) = self.touch_point {
                let local = (p - self.pos).rot(-self.heading) / self.size;
                let same = local.y * side(i) > 0.;
                let pair = if local.x > 18. {
                    0
                } else if local.x > 0. {
                    1
                } else if local.x > -18. {
                    2
                } else {
                    3
                };
                if same && i % 4 == pair {
                    r = r.lerp(
                        self.leg_base(i) + V::new(r.x * 0.35, side(i) * 12.),
                        self.gesture_strength * 0.55,
                    );
                }
            }
        }
        if self.mode == Mode::Feed
            && self
                .food
                .is_some_and(|f| matches!(f.stage, HuntStage::Secure | HuntStage::Wrap))
        {
            if let Some(f) = self.food {
                let contact = (f.pos - self.pos).rot(-self.heading) / self.size;
                let stroke =
                    (std::f32::consts::PI * ((f.stage_age * 2.5 + i as f32 * 0.13).fract())).sin();
                if i.is_multiple_of(4) {
                    r = r.lerp(contact, 0.38 * stroke);
                }
                if f.stage == HuntStage::Wrap && i % 4 == 3 {
                    r = r.lerp(V::new(-15., side(i) * 8.), 0.42 * stroke);
                }
            }
        }
        if self.mode == Mode::Weave && i % 4 == 3 {
            if let Some(knot) = self
                .edge_knot
                .filter(|_| (self.target - self.pos).len() < 9. * self.size)
            {
                let local = (knot - self.pos).rot(-self.heading) / self.size;
                if local.x < 0. && (local.y * side(i) > -1. || i == 3) {
                    return self.legal_toe(i, knot);
                }
            }
        }
        let goal = self.world(r);
        if self.species == Species::DarwinBark
            && self.web_enabled
            && matches!(
                self.mode,
                Mode::Weave | Mode::Hub | Mode::Probe | Mode::Returning
            )
        {
            if let Some(support) = self.threads.nearest_support(goal, 10. * self.size) {
                // Reach for close, real strands without forcibly snapping a planted foot.
                return goal.lerp(support, 0.82);
            }
        }
        goal
    }
    fn step_feet(&mut self, dt: f32, intended_velocity: V) {
        let pace = (self.velocity.len() / self.size).min(180.);
        let stride = match self.species {
            Species::Wolf => 1.02,
            Species::Jumping => 0.80,
            Species::DarwinBark => 1.13,
        };
        for i in 0..8 {
            // At a slow silk contact, a planted tarsus can follow the slight movement
            // of the supporting thread, rather than skating across the shaking web.
            if self.species == Species::DarwinBark
                && self.web_enabled
                && pace < 16.
                && self.legs[i].progress >= 1.
                && matches!(self.mode, Mode::Weave | Mode::Hub | Mode::Probe)
            {
                let foot = self.legs[i].foot;
                if let Some(grip) = self.threads.nearest_support(foot, 3.5 * self.size) {
                    let to = grip - foot;
                    let shift =
                        to.norm() * (to.len() * (dt * 9.).min(1.)).min(24. * self.size * dt);
                    if self.toe_violation(i, foot + shift, self.pos, self.heading)
                        <= self.toe_violation(i, foot, self.pos, self.heading) + 0.001
                    {
                        let leg = &mut self.legs[i];
                        leg.foot = leg.foot + shift;
                        leg.start = leg.start + shift;
                        leg.dest = leg.dest + shift;
                    }
                }
            }
            let l = &mut self.legs[i];
            if l.progress < 1. {
                let rate = match self.species {
                    Species::Wolf => (6.5 + pace * 0.052) / stride,
                    Species::Jumping => (6.1 + pace * 0.039) / stride,
                    Species::DarwinBark => (5.9 + pace * 0.043) / stride,
                };
                let lag = [1., 1.12, 0.93, 1.04][i % 4]
                    * (0.94 + 0.06 * (self.elapsed * 3. + i as f32 * 1.4).sin());
                let cap = match self.species {
                    Species::Wolf => 760.,
                    Species::Jumping => 650.,
                    Species::DarwinBark => 700.,
                };
                let distance = (l.dest - l.start).len() / self.size;
                let rate = (rate * lag).min(cap / (distance.max(1.) * 1.5));
                l.progress = (l.progress + dt * rate).min(1.);
                let t = l.progress * l.progress * (3. - 2. * l.progress);
                let wanted = l.start.lerp(l.dest, t);
                let old = l.foot;
                let step = wanted - old;
                let bounded = old + step.norm() * step.len().min(cap * self.size * dt);
                // This toe is in swing, so it can steer in the air to stay inside the
                // anatomical reach/side envelope while the body rotates beneath it.
                let legal = self.legal_toe(i, bounded);
                self.legs[i].foot = legal;
            }
        }
        // Alternating support tripods/tetrapods emerge from phase preference and demand.
        // Select overdue toes first, but always keep at least four other feet planted.
        let lifted = self.legs.iter().filter(|l| l.progress < 1.).count();
        let max_lift = if self.species == Species::Jumping && pace < 18. {
            2usize
        } else {
            4usize
        };
        let mut slots = max_lift.saturating_sub(lifted);
        let mut best_group = self.phase;
        let mut demand = [0.0_f32; 2];
        let mut errors = [0.; 8];
        let mut goals = [V::default(); 8];
        for i in 0..8 {
            if self.legs[i].progress >= 1. {
                goals[i] = self.foot_goal(i);
                let edge_reach = self.mode == Mode::Weave
                    && self.edge_knot.is_some()
                    && i % 4 == 3
                    && (self.target - self.pos).len() < 9. * self.size;
                let forecast = if edge_reach {
                    0.
                } else {
                    (self.angular_velocity * 0.13).clamp(-0.54, 0.54)
                };
                let ahead = self.pos
                    + (goals[i] - self.pos).rot(forecast)
                    + intended_velocity * if edge_reach { 0. } else { 0.05 };
                goals[i] = self.legal_toe(i, ahead);
                errors[i] = (goals[i] - self.legs[i].foot).len() / self.size;
                demand[(i % 4 + i / 4) % 2] += errors[i];
            }
        }
        if demand[1 - self.phase] > demand[self.phase] * 1.22 {
            best_group = 1 - self.phase;
        }
        let mut started = false;
        for _ in 0..4 {
            if slots == 0 {
                break;
            }
            let mut best = None;
            let mut max = 0.;
            for (i, e) in errors.iter().enumerate() {
                let same = (i % 4 + i / 4) % 2 == best_group;
                let variation = 1. + 0.10 * (self.gait + i as f32 * 2.3).sin();
                let edge_reach = self.mode == Mode::Weave
                    && self.edge_knot.is_some()
                    && i % 4 == 3
                    && (self.target - self.pos).len() < 9. * self.size;
                let threshold = (if edge_reach {
                    0.85
                } else if same {
                    5.3
                } else {
                    11.7
                }) * stride
                    * (1. + (i % 4) as f32 * 0.04)
                    * variation;
                if *e > threshold && *e > max {
                    best = Some(i);
                    max = *e;
                }
            }
            let Some(i) = best else { break };
            let dest = goals[i];
            let l = &mut self.legs[i];
            l.start = l.foot;
            l.dest = dest;
            l.progress = 0.;
            errors[i] = 0.;
            slots -= 1;
            started = true;
        }
        if started {
            self.phase = 1 - best_group;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn motion_stays_in_bounds_and_finite() {
        let b = Bounds {
            left: -1920.,
            top: -200.,
            right: 1920.,
            bottom: 1080.,
        };
        let mut s = Spider::new(b, V::new(0., 0.));
        for i in 0..20_000 {
            let cursor = V::new(
                ((i as f32) * 0.012).sin() * 1600.,
                ((i as f32) * 0.006).cos() * 400. + 500.,
            );
            s.tick(1. / 60., cursor, b);
            assert!(s.pos.x >= b.left && s.pos.x <= b.right);
            assert!(s.pos.y >= b.top && s.pos.y <= b.bottom);
            assert!(s.heading.is_finite());
            assert!(s
                .legs
                .iter()
                .all(|l| l.foot.x.is_finite() && (l.foot - s.pos).len() < 170.));
        }
    }
    #[test]
    fn web_finishes() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 900.,
            bottom: 700.,
        };
        let mut s = Spider::new(b, V::new(-500., -500.));
        s.rebuild(b);
        for _ in 0..10800 {
            s.tick(1. / 60., V::new(-500., -500.), b);
        }
        assert!(s.silk >= 0.99);
    }
    #[test]
    fn jumping_launch_has_windup_arc_touchdown_and_refractory_interval() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1000.,
            bottom: 800.,
        };
        let start = Spider::new(b, V::default()).pos;
        let cursor = start + V::new(-100., 0.);
        let mut s = Spider::new(b, cursor);
        s.set_species(Species::Jumping, b);
        let (mut crouched, mut apex, mut descended, mut landed) = (false, 0.0_f32, false, false);
        let mut previous_lift = 0.;
        for _ in 0..180 {
            s.tick(1. / 60., cursor, b);
            if s.mode == Mode::Crouch && s.crouch > 0.5 {
                crouched = true;
            }
            if s.mode == Mode::Pounce {
                assert!(crouched);
                apex = apex.max(s.lift);
                if s.lift < previous_lift {
                    descended = true;
                }
                assert!((s.pos - s.silk_anchor).len() <= 130.);
            }
            if s.mode == Mode::Land {
                assert!(descended && s.lift == 0.);
                landed = true;
            }
            previous_lift = s.lift;
        }
        assert!(crouched && apex > 0.94 && descended && landed);
        assert!(s.elapsed < s.next_curiosity && s.lift == 0.);
    }
    #[test]
    fn darwin_settles_at_hub_and_probes_a_moving_nearby_strand() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1000.,
            bottom: 800.,
        };
        let far = V::new(-800., -800.);
        let mut s = Spider::new(b, far);
        s.set_species(Species::DarwinBark, b);
        for _ in 0..14400 {
            s.tick(1. / 60., far, b);
            if s.mode == Mode::Hub && s.threads.complete() {
                break;
            }
        }
        assert_eq!(s.mode, Mode::Hub);
        assert_eq!(s.silk, 1.);
        assert!((s.pos - s.web).len() < 8.);
        // Move through the outer portion of the web without crossing the body alarm radius.
        let cursor = s.web + V::new(-95., 0.);
        s.prev_cursor = cursor + V::new(-2., 0.);
        let mut probed = false;
        for i in 0..45 {
            s.tick(
                1. / 60.,
                cursor + V::new((i as f32 * 0.1).sin() * 8., 0.),
                b,
            );
            probed |= s.mode == Mode::Probe;
        }
        assert!(probed);
        for _ in 0..240 {
            s.tick(1. / 60., far, b);
        }
        assert_eq!(s.mode, Mode::Hub);
    }
    #[test]
    fn grounded_foot_support_is_retained_while_walking() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1300.,
            bottom: 850.,
        };
        let far = V::new(-900., -800.);
        let mut s = Spider::new(b, far);
        s.web_enabled = false;
        s.set_tease(false);
        let mut moved = 0.;
        for _ in 0..720 {
            let p = s.pos;
            let before = s.legs;
            s.tick(1. / 60., far, b);
            moved += (s.pos - p).len();
            assert!(s.legs.iter().filter(|l| l.progress >= 1.).count() >= 4);
            for (old, new) in before.iter().zip(s.legs.iter()) {
                if old.progress >= 1. && new.progress >= 1. {
                    assert!((old.foot - new.foot).len() < 0.001);
                }
            }
        }
        assert!(moved > 60.);
    }
    #[test]
    fn darwin_from_disabled_wolf_finishes_with_pointer_stationary_on_hub() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1536.,
            bottom: 864.,
        };
        let far = V::new(10., 10.);
        let mut s = Spider::new(b, far);
        s.resize(1.5);
        s.set_web_enabled(false);
        s.set_species(Species::DarwinBark, b);
        assert!(s.web_enabled);
        let cursor = s.web;
        let mut attached = false;
        let mut first_silk = None;
        for _ in 0..12600 {
            s.tick(1. / 60., cursor, b);
            attached |= s.attaching > 0.;
            if first_silk.is_none() && s.threads.segments().next().is_some() {
                first_silk = Some(s.elapsed);
            }
            if s.threads.complete() {
                break;
            }
        }
        assert!(attached && first_silk.is_some_and(|t| t < 8.));
        assert!(s.threads.complete());
    }
    #[test]
    fn explicit_rebuild_enables_web_and_visual_pointer_sample_is_independent() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1536.,
            bottom: 864.,
        };
        let mut s = Spider::new(b, V::default());
        s.set_web_enabled(false);
        s.rebuild(b);
        assert!(s.web_enabled);
        let p = s.pos;
        let ghost = p + V::new(40., -10.);
        s.set_play_line(Some(ghost));
        s.reset_cursor_sample(ghost);
        assert!((s.play_line.unwrap() - ghost).len() < 0.001);
        assert!((s.pos - p).len() < 0.001);
        assert_eq!(s.cursor_speed, 0.);
        s.set_play_line(None);
        assert!(s.play_line.is_none());
    }
    #[test]
    fn deliberate_food_at_far_corner_is_eaten_even_under_stationary_mouse() {
        let b = Bounds {
            left: -1536.,
            top: 0.,
            right: 0.,
            bottom: 864.,
        };
        for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
            let mut s = Spider::new(b, V::new(-100., 800.));
            s.resize(1.5);
            s.set_species(species, b);
            let click = V::new(b.left + 1., b.top + 1.);
            let start = s.pos;
            assert!(s.offer_food_at(b, click));
            let prey = s.food.unwrap().pos;
            assert!((prey - b.clamp(click, 6.)).len() < 0.01);
            for _ in 0..3600 {
                s.tick(1. / 60., click, b);
                if s.food.is_none() {
                    break;
                }
            }
            assert!(
                s.food.is_none() && s.care.meals == 1,
                "food missed by {species:?} at {:?}",
                s.pos
            );
            assert!((s.pos - start).len() > 500. && (s.pos - prey).len() < 39.);
        }
    }
    #[test]
    fn all_four_explicit_corner_webs_can_be_physically_completed() {
        let b = Bounds {
            left: -1200.,
            top: -900.,
            right: 336.,
            bottom: -36.,
        };
        let far = V::new(700., 500.);
        for corner in [
            Corner::TopLeft,
            Corner::TopRight,
            Corner::BottomLeft,
            Corner::BottomRight,
        ] {
            let mut s = Spider::new(b, far);
            s.resize(1.5);
            s.set_species(Species::DarwinBark, b);
            s.set_web_corner(b, Some(corner), far);
            for _ in 0..18000 {
                s.tick(1. / 60., far, b);
                if s.threads.complete() {
                    break;
                }
            }
            assert!(
                s.threads.complete(),
                "corner {:?} unfinished at {} (mode {:?}, pos {:?}, target {:?})",
                corner,
                s.silk,
                s.mode,
                s.pos,
                s.threads.next_target()
            );
            assert_eq!(s.web_corner, corner);
            assert!(!s.web_auto);
        }
    }
    #[test]
    fn mesh_pose_has_raised_swing_feet_and_never_raises_planted_feet() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1536.,
            bottom: 864.,
        };
        let cursor = V::new(-500., -500.);
        let mut s = Spider::new(b, cursor);
        s.set_tease(false);
        s.set_web_enabled(false);
        let mut highest = 0.0_f32;
        for _ in 0..600 {
            s.tick(1. / 60., cursor, b);
            assert!(s.body_roll().abs() <= 0.20 && s.body_pitch().abs() <= 0.20);
            for i in 0..8 {
                let z = s.foot_lift(i);
                assert!((0.0..=1.0).contains(&z));
                if s.legs[i].progress >= 1. {
                    assert_eq!(z, 0.);
                }
                highest = highest.max(z);
            }
        }
        assert!(highest > 0.95);
        s.replant();
        assert!((0..8).all(|i| s.foot_lift(i) == 0.));
    }
    #[test]
    fn same_corner_rebuild_yields_different_physically_woven_patterns() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1536.,
            bottom: 864.,
        };
        let far = V::new(-500., -500.);
        let mut s = Spider::new(b, far);
        s.resize(1.5);
        s.set_species(Species::DarwinBark, b);
        s.set_web_corner(b, Some(Corner::BottomRight), far);
        let first_hub = s.web;
        for _ in 0..18000 {
            s.tick(1. / 60., far, b);
            if s.threads.complete() {
                break;
            }
        }
        assert!(
            s.threads.complete(),
            "first physical web unfinished at {}",
            s.silk
        );
        let first: Vec<_> = s.threads.segments().map(|(a, b, _)| (a, b)).collect();
        assert!(first.len() > 20);
        s.rebuild(b);
        assert_eq!(s.web_corner, Corner::BottomRight);
        assert!(!s.web_auto);
        assert!(
            s.threads.segments().next().is_none(),
            "rebuild must begin with no capture strands"
        );
        assert!(
            (s.web - first_hub).len() > 3.,
            "same-corner rebuild must vary hub"
        );
        for _ in 0..18000 {
            s.tick(1. / 60., far, b);
            if s.threads.complete() {
                break;
            }
        }
        assert!(
            s.threads.complete(),
            "second physical web unfinished at {}",
            s.silk
        );
        let next: Vec<_> = s.threads.segments().map(|(a, b, _)| (a, b)).collect();
        assert!(next.len() > 20);
        assert!(
            next.len() != first.len()
                || next
                    .iter()
                    .zip(first)
                    .any(|((a, b), (c, d))| (*a - c).len() > 3. || (*b - d).len() > 3.)
        );
    }
    #[test]
    fn swing_tension_tracks_radial_force_and_clears_on_landing() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1536.,
            bottom: 864.,
        };
        let cursor = V::new(-700., -500.);
        let mut s = Spider::new(b, cursor);
        s.set_tease(false);
        assert!(s.start_swing(b));
        let radius = (s.pos - s.tether.unwrap()).len();
        let mut max = 0.0_f32;
        let mut min = 1.0_f32;
        for _ in 0..240 {
            s.tick(1. / 60., cursor, b);
            if let Some(a) = s.tether {
                max = max.max(s.tether_tension);
                min = min.min(s.tether_tension);
                assert!((0.0..=1.0).contains(&s.tether_tension));
                assert!(((s.pos - a).len() - radius).abs() < 0.05);
            } else {
                assert_eq!(s.tether_tension, 0.);
                break;
            }
        }
        assert!(max > 0.25 && max - min > 0.04 && s.tether.is_none());
    }
    #[test]
    fn sustained_turning_never_crosses_body_midline_or_slides_planted_ground_toes() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1536.,
            bottom: 864.,
        };
        for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
            let mut s = Spider::new(b, V::new(-500., -500.));
            s.resize(1.5);
            s.set_species(species, b);
            s.set_web_enabled(false);
            let mut samples = 0;
            for n in 0..3600 {
                let t = n as f32 / 60.;
                let mouse = if n % 900 < 600 {
                    s.pos + V::new(100. + 65. * (t * 0.8).sin(), 0.).rot(t * 2.4)
                } else {
                    V::new(-500., -500.)
                };
                let prev = s.legs;
                let mode = s.mode;
                s.tick(1. / 60., mouse, b);
                if !matches!(mode, Mode::Pounce | Mode::Swing)
                    && !matches!(s.mode, Mode::Pounce | Mode::Swing)
                {
                    for (i, (previous, leg)) in prev.iter().zip(s.legs.iter()).enumerate() {
                        let f = (leg.foot - s.pos).rot(-s.heading) / s.size;
                        assert!(f.y * side(i) >= -0.05, "{:?} leg {i} crossed body", species);
                        if previous.progress >= 1. && leg.progress >= 1. {
                            assert!((previous.foot - leg.foot).len() < 0.01);
                        }
                        samples += 1;
                    }
                }
            }
            assert!(samples > 20000);
        }
    }
    #[test]
    fn complete_swing_has_gradual_tuck_rope_aligned_orientation_and_recovery() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1536.,
            bottom: 864.,
        };
        for species in [Species::Wolf, Species::Jumping, Species::DarwinBark] {
            let cursor = V::new(-600., -600.);
            let mut s = Spider::new(b, cursor);
            s.set_species(species, b);
            s.set_web_enabled(false);
            s.set_tease(false);
            assert!(s.start_swing(b));
            let mut peak = 0.0_f32;
            let mut ended = false;
            for _ in 0..240 {
                let old = s.legs;
                let oldp = s.pos;
                let oldh = s.heading;
                let oldlift = s.lift;
                let air = s.mode == Mode::Swing;
                s.tick(1. / 60., cursor, b);
                peak = peak.max(s.lift);
                if air && s.mode == Mode::Swing {
                    assert!(angle_delta(oldh, s.heading).abs() < 0.06);
                    assert!((s.lift - oldlift).abs() < 0.06);
                    for (previous, leg) in old.iter().zip(s.legs.iter()) {
                        let offset = ((leg.foot - s.pos) - (previous.foot - oldp)).len() / s.size;
                        assert!(offset < 6., "{:?} swing toe jumped {}", species, offset);
                    }
                    if s.mode_time > 1.3 {
                        let rope = s.pos - s.tether.unwrap();
                        assert!(angle_delta(s.heading, rope.y.atan2(rope.x)).abs() < 0.85);
                    }
                } else if s.tether.is_none() && s.lift <= 0.001 && s.mode != Mode::Swing {
                    ended = true;
                    break;
                }
            }
            assert!(ended && peak > 0.25 && s.tether_tension == 0.);
        }
    }
    #[test]
    fn repeated_benign_cursor_becomes_familiar_but_sudden_threat_still_matters() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1536.,
            bottom: 864.,
        };
        let mut s = Spider::new(b, V::default());
        s.set_species(Species::Jumping, b);
        s.set_web_enabled(false);
        s.set_tease(false);
        for _ in 0..4200 {
            let safe = s.pos + V::new(-110., 0.);
            s.tick(1. / 60., safe, b);
        }
        let familiar = s.behavior();
        assert!(familiar.habituation > 0.85 && familiar.vigilance < 0.3);
        let at = s.pos;
        s.tick(1. / 60., at, b);
        let startled = s.behavior();
        assert_eq!(startled.motive, Motive::Avoid);
        assert!(
            startled.vigilance > familiar.vigilance && startled.habituation < familiar.habituation
        );
    }
    #[test]
    fn species_choose_distinct_bouts_in_quiet_conditions() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1536.,
            bottom: 864.,
        };
        let far = V::new(-800., -800.);
        let mut wolf = Spider::new(b, far);
        wolf.set_web_enabled(false);
        wolf.set_tease(false);
        let mut jumper = Spider::new(b, far);
        jumper.set_species(Species::Jumping, b);
        jumper.set_web_enabled(false);
        jumper.set_tease(false);
        let (mut ambush, mut observe, mut wolf_dist, mut jump_dist) = (0, 0, 0.0_f32, 0.0_f32);
        for _ in 0..5400 {
            let p = wolf.pos;
            let q = jumper.pos;
            wolf.tick(1. / 60., far, b);
            jumper.tick(1. / 60., far, b);
            wolf_dist += (p - wolf.pos).len();
            jump_dist += (q - jumper.pos).len();
            ambush += (wolf.behavior().motive == Motive::Ambush) as usize;
            observe +=
                matches!(jumper.behavior().motive, Motive::Scan | Motive::Investigate) as usize;
        }
        assert!(
            ambush > 1600 && observe > 1000,
            "wolf {ambush} jumper {observe}"
        );
        assert!(wolf_dist > 120. && jump_dist > 120.);
        assert!(wolf.behavior().action_count < jumper.behavior().action_count);
    }
    #[test]
    fn earned_meal_starts_grooming_and_recovers_energy() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1536.,
            bottom: 864.,
        };
        let far = V::new(-500., -500.);
        let mut s = Spider::new(b, far);
        s.set_web_enabled(false);
        s.set_tease(false);
        s.energy = 0.44;
        let click = s.pos + V::new(-75., 0.);
        assert!(s.offer_food_at(b, click));
        for _ in 0..1500 {
            s.tick(1. / 60., far, b);
            if s.care.meals > 0 {
                break;
            }
        }
        assert_eq!(s.care.meals, 1);
        assert_eq!(s.behavior().motive, Motive::Groom);
        assert!(s.behavior().energy > 0.65);
        let mut recovered = false;
        for _ in 0..360 {
            s.tick(1. / 60., far, b);
            recovered |= s.behavior().motive == Motive::Recover;
        }
        assert!(recovered && s.behavior().energy > 0.7);
    }
    #[test]
    fn darwin_edge_anchor_requires_real_toe_or_spinner_contact_with_body_inside() {
        let b = Bounds {
            left: 0.,
            top: 0.,
            right: 1536.,
            bottom: 864.,
        };
        let far = V::new(-500., -500.);
        let mut s = Spider::new(b, far);
        s.resize(1.5);
        s.set_species(Species::DarwinBark, b);
        s.set_web_corner(b, Some(Corner::BottomRight), far);
        let mut edge_contacts = 0;
        for _ in 0..18000 {
            let knot = s.threads.next_target();
            let before = s.threads.progress();
            let p = s.pos;
            let toes = s.legs;
            let spinner = s.world(V::new(-13., 0.));
            s.tick(1. / 60., far, b);
            if let Some(k) = knot {
                let pad = (k.x - b.left)
                    .min(b.right - k.x)
                    .min(k.y - b.top)
                    .min(b.bottom - k.y);
                if pad < 12. && s.threads.progress() > before + 0.0001 {
                    let torso = (p.x - b.left)
                        .min(b.right - p.x)
                        .min(p.y - b.top)
                        .min(b.bottom - p.y);
                    assert!(
                        torso >= 22. * s.size - 0.15,
                        "torso reached clipping zone: {}",
                        torso
                    );
                    assert!(
                        (p - k).len() > 12.,
                        "body center itself was used for edge attachment"
                    );
                    let contact = [0usize, 3, 4, 7]
                        .into_iter()
                        .filter(|i| toes[*i].progress >= 1.)
                        .map(|i| (toes[i].foot - k).len())
                        .fold((spinner - k).len(), f32::min);
                    assert!(
                        contact <= 8.0,
                        "edge attachment lacked actual contact: {}",
                        contact
                    );
                    edge_contacts += 1;
                }
            }
            if s.threads.complete() {
                break;
            }
        }
        assert!(
            s.threads.complete() && edge_contacts >= 2,
            "edge contact count {}",
            edge_contacts
        );
    }
}

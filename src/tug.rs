//! Consent-gated, purely numerical cursor tug policy.
//! No OS input function in this module. The host must independently verify
//! local desktop context, mouse-button/Escape state, monitor bounds and consent.
use crate::sim::V;

const MAX_PULL: f32 = 24.;
const PULL_SECONDS: f32 = 0.28;
const WINDUP: f32 = 0.10;
const IDLE_SECONDS: f32 = 1.70;
const HAND_DRIFT: f32 = 1.5;
const MAX_DISTANCE: f32 = 112.;

struct Pull {
    from: V,
    to: V,
    expected: V,
    elapsed: f32,
}

pub struct TugController {
    enabled: bool,
    idle: f32,
    cooldown: f32,
    prior: Option<V>,
    active: Option<Pull>,
    line: Option<V>,
    rng: u64,
}
impl Default for TugController {
    fn default() -> Self {
        Self::new()
    }
}
fn finite(p: V) -> bool {
    p.x.is_finite() && p.y.is_finite()
}
impl TugController {
    pub fn new() -> Self {
        // UI consent is never inferred from preferences or startup arguments.
        Self {
            enabled: false,
            idle: 0.,
            cooldown: 0.,
            prior: None,
            active: None,
            line: None,
            rng: 0x91a8e5d69602e81e,
        }
    }
    pub fn enabled(&self) -> bool {
        self.enabled
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        self.stop();
        self.cooldown = if enabled { 3. } else { 0. };
        self.prior = None;
    }
    /// Cancel immediately; explicit user preference remains unchanged unless
    /// the host disables it (for example on Escape).
    pub fn stop(&mut self) {
        self.idle = 0.;
        self.active = None;
        self.line = None;
        self.prior = None;
        self.cooldown = self.cooldown.max(8.);
    }
    pub fn line(&self) -> Option<V> {
        self.line
    }
    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng as u32) as f32 / u32::MAX as f32
    }
    /// A requested position is bounded and relative to the initial endpoint.
    /// It is a proposal, not an OS operation; the host may veto it at any moment.
    pub fn tick(&mut self, dt: f32, cursor: V, spider: V, allowed: bool) -> Option<V> {
        if !self.enabled
            || !allowed
            || !finite(cursor)
            || !finite(spider)
            || !dt.is_finite()
            || dt <= 0.
        {
            if self.active.is_some() {
                self.stop();
            }
            self.idle = 0.;
            self.prior = None;
            self.line = None;
            return None;
        }
        if dt > 0.10 {
            self.stop();
            return None;
        }
        let dt = dt.clamp(0.001, 0.06);
        self.cooldown = (self.cooldown - dt).max(0.);
        if let Some(mut p) = self.active.take() {
            // Compare observed pointer to last requested position. Any manual
            // movement (including a failed OS move) terminates the pull.
            if (cursor - p.expected).len() > HAND_DRIFT {
                self.stop();
                return None;
            }
            p.elapsed += dt;
            if p.elapsed > WINDUP + PULL_SECONDS {
                self.line = None;
                self.idle = 0.;
                self.prior = Some(cursor);
                return None;
            }
            if p.elapsed < WINDUP {
                self.line = Some(cursor);
                self.active = Some(p);
                return None;
            }
            let u = ((p.elapsed - WINDUP) / PULL_SECONDS).clamp(0., 1.);
            let k = u * u * (3. - 2. * u);
            let target = p.from.lerp(p.to, k);
            if (target - p.from).len() > MAX_PULL + 0.001 {
                self.stop();
                return None;
            }
            p.expected = target;
            self.line = Some(target);
            self.active = Some(p);
            return Some(target);
        }
        let still = self.prior.is_some_and(|p| (cursor - p).len() < 0.6);
        self.prior = Some(cursor);
        if still {
            self.idle += dt;
        } else {
            self.idle = 0.;
        }
        let delta = spider - cursor;
        let d = delta.len();
        if self.cooldown <= 0. && self.idle >= IDLE_SECONDS && (34.0..=MAX_DISTANCE).contains(&d) {
            let length = 12. + self.rand() * 12.;
            let twist = (self.rand() - 0.5) * 0.65;
            let to = cursor + delta.norm().rot(twist) * length.min(d * 0.42);
            self.cooldown = 20. + self.rand() * 25.;
            self.line = Some(cursor);
            self.active = Some(Pull {
                from: cursor,
                to,
                expected: cursor,
                elapsed: 0.,
            });
            self.idle = 0.;
        }
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_disabled_and_blocked_never_move() {
        let mut t = TugController::new();
        for _ in 0..600 {
            assert!(t
                .tick(0.016, V::new(10., 10.), V::new(90., 10.), true)
                .is_none());
        }
        t.set_enabled(true);
        for _ in 0..600 {
            assert!(t
                .tick(0.016, V::new(10., 10.), V::new(90., 10.), false)
                .is_none());
        }
        assert!(t.line().is_none());
    }
    #[test]
    fn one_short_bounded_pull_after_idle() {
        let mut t = TugController::new();
        t.set_enabled(true);
        let start = V::new(100., 100.);
        let mut p = start;
        let mut count = 0;
        let mut duration = 0.;
        for _ in 0..600 {
            if let Some(v) = t.tick(0.016, p, V::new(180., 100.), true) {
                assert!((v - start).len() <= MAX_PULL + 0.01);
                assert!(v.x >= start.x);
                p = v;
                count += 1;
                duration += 0.016;
            }
        }
        assert!(count > 0);
        assert!(duration <= PULL_SECONDS + 0.03);
        assert!((p - start).len() > 1.);
        assert!(t.line().is_none());
    }
    #[test]
    fn physical_motion_and_gate_abort_active_pull() {
        let mut t = TugController::new();
        t.set_enabled(true);
        let start = V::new(100., 100.);
        let mut p = start;
        let mut did = false;
        for _ in 0..600 {
            if let Some(v) = t.tick(0.016, p, V::new(180., 100.), true) {
                p = v;
                did = true;
                break;
            }
        }
        assert!(did);
        let hand = p + V::new(13., -7.);
        assert!(t.tick(0.016, hand, V::new(180., 100.), true).is_none());
        assert!(t.line().is_none());
        assert!(t.tick(0.016, hand, V::new(180., 100.), false).is_none());
        t.set_enabled(false);
        assert!(!t.enabled());
    }
}

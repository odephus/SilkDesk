//! Local behavioral conditioning, not a literal animal IQ or emotion measure.
//! Values are simulation parameters; no cursor history, screen content, or
//! network data is retained.
const HISTORY_LIMIT: usize = 120;
const SAMPLE_INTERVAL: f32 = 4.0;

#[derive(Debug, Clone, Copy)]
pub struct CareSample {
    pub elapsed: f32,
    pub trust: f32,
    pub hunger: f32,
    pub stress: f32,
}

#[derive(Debug, Clone)]
pub struct Care {
    pub trust: f32,
    pub hunger: f32,
    pub stress: f32,
    pub meals: u32,
    pub elapsed: f32,
    history: Vec<CareSample>,
    last_sample: f32,
    last_startle: f32,
}
impl Default for Care {
    fn default() -> Self {
        Self::new()
    }
}
fn percent(x: f32, fallback: f32) -> f32 {
    if x.is_finite() {
        x.clamp(0., 100.)
    } else {
        fallback
    }
}
impl Care {
    pub fn new() -> Self {
        let mut s = Self {
            trust: 42.,
            hunger: 55.,
            stress: 14.,
            meals: 0,
            elapsed: 0.,
            history: Vec::with_capacity(HISTORY_LIMIT),
            last_sample: 0.,
            last_startle: -100.,
        };
        s.record();
        s
    }
    pub fn history(&self) -> &[CareSample] {
        &self.history
    }
    fn record(&mut self) {
        if self.history.len() >= HISTORY_LIMIT {
            self.history.remove(0);
        }
        self.history.push(CareSample {
            elapsed: self.elapsed,
            trust: self.trust,
            hunger: self.hunger,
            stress: self.stress,
        });
        self.last_sample = self.elapsed;
    }
    fn limit(&mut self) {
        self.trust = percent(self.trust, 42.);
        self.hunger = percent(self.hunger, 55.);
        self.stress = percent(self.stress, 14.);
    }
    /// Background metabolic change and a tiny response to proximity/motion.
    /// dt is measured in active simulation seconds, so hiding or closing the
    /// pet does not punish its keeper. Cursor metrics are not persisted.
    pub fn tick(&mut self, dt: f32, cursor_dist: f32, cursor_speed: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.25);
        self.elapsed += dt;
        self.hunger += dt * 0.032;
        let near = cursor_dist.is_finite() && cursor_dist < 150.;
        let speed = if cursor_speed.is_finite() {
            cursor_speed.max(0.)
        } else {
            0.
        };
        if near && speed > 480. {
            let intensity = ((speed - 480.) / 920.).clamp(0., 1.);
            self.stress += dt * (3.0 + 8.0 * intensity) * (1. - self.trust / 160.);
            self.trust -= dt * (0.025 + 0.11 * intensity);
        } else {
            self.calm(dt);
            if near && speed < 85. && cursor_dist > 42. && self.stress < 28. {
                self.trust += dt * (0.035 + 0.045 * (1. - self.trust / 100.));
            }
        }
        // Hunger slowly changes confidence, not an abrupt mood penalty.
        if self.hunger > 78. {
            self.trust -= dt * 0.02 * (self.hunger - 78.) / 22.;
        }
        self.limit();
        if self.elapsed - self.last_sample >= SAMPLE_INTERVAL {
            self.record();
        }
    }
    /// Call only when the insect has actually been eaten.
    pub fn fed(&mut self) {
        let appetite = self.hunger / 100.;
        self.hunger -= 22. + 12. * appetite;
        self.trust += 7. + 7. * appetite;
        self.stress -= 12.;
        self.meals = self.meals.saturating_add(1);
        self.limit();
        self.record();
    }
    /// Bounded one-shot startle; cooldown prevents repeated per-frame loss.
    pub fn startled(&mut self, strength: f32) {
        if !strength.is_finite() || self.elapsed - self.last_startle < 1.25 {
            return;
        }
        let s = strength.clamp(0., 1.);
        if s < 0.05 {
            return;
        }
        self.last_startle = self.elapsed;
        self.stress += s * (11. - self.trust * 0.045);
        self.trust -= s * (1.5 + self.hunger * 0.015);
        self.limit();
        self.record();
    }
    pub fn calm(&mut self, dt: f32) {
        if dt.is_finite() && dt > 0. {
            let dt = dt.min(0.25);
            self.stress -= 0.9 * dt;
            self.limit();
        }
    }
    /// Plain versioned text, bounded history and no personal/screen information.
    pub fn serialize(&self) -> String {
        let mut result = format!(
            "silkdesk-care-v1\n{:.3},{:.3},{:.3},{},{:.3}\n",
            self.trust, self.hunger, self.stress, self.meals, self.elapsed
        );
        use std::fmt::Write;
        for s in &self.history {
            let _ = writeln!(
                result,
                "{:.3},{:.3},{:.3},{:.3}",
                s.elapsed, s.trust, s.hunger, s.stress
            );
        }
        result
    }
    /// Accept only a small known schema. Invalid data falls back to a fresh pet.
    pub fn restore(data: &str) -> Self {
        if data.len() > 16 * 1024 {
            return Self::new();
        }
        let mut lines = data.lines();
        if lines.next() != Some("silkdesk-care-v1") {
            return Self::new();
        }
        let Some(header) = lines.next() else {
            return Self::new();
        };
        let vals: Vec<_> = header.split(',').collect();
        if vals.len() != 5 {
            return Self::new();
        }
        let (Ok(trust), Ok(hunger), Ok(stress), Ok(meals), Ok(elapsed)) = (
            vals[0].parse::<f32>(),
            vals[1].parse::<f32>(),
            vals[2].parse::<f32>(),
            vals[3].parse::<u32>(),
            vals[4].parse::<f32>(),
        ) else {
            return Self::new();
        };
        if !elapsed.is_finite() || elapsed < 0. || elapsed > 30_000_000. {
            return Self::new();
        }
        let (mut s, mut previous) = (Self::new(), -1.);
        s.trust = percent(trust, 42.);
        s.hunger = percent(hunger, 55.);
        s.stress = percent(stress, 14.);
        s.meals = meals;
        s.elapsed = elapsed;
        s.history.clear();
        for line in lines.take(HISTORY_LIMIT) {
            let v: Vec<_> = line.split(',').collect();
            if v.len() != 4 {
                continue;
            }
            let (Ok(t), Ok(a), Ok(b), Ok(c)) = (
                v[0].parse::<f32>(),
                v[1].parse::<f32>(),
                v[2].parse::<f32>(),
                v[3].parse::<f32>(),
            ) else {
                continue;
            };
            if !t.is_finite()
                || t < previous
                || t < 0.
                || t > elapsed + 0.003
                || !a.is_finite()
                || !b.is_finite()
                || !c.is_finite()
            {
                continue;
            }
            previous = t;
            s.history.push(CareSample {
                elapsed: t,
                trust: percent(a, s.trust),
                hunger: percent(b, s.hunger),
                stress: percent(c, s.stress),
            });
        }
        s.record();
        s.last_startle = s.elapsed - 2.;
        s
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_feeding_improves_relationship() {
        let mut c = Care::new();
        let (t, h) = (c.trust, c.hunger);
        c.fed();
        assert!(c.trust > t && c.hunger < h);
        assert_eq!(c.meals, 1);
    }
    #[test]
    fn startling_has_cooldown_and_recovers() {
        let mut c = Care::new();
        c.startled(1.);
        let (t, s) = (c.trust, c.stress);
        c.startled(1.);
        assert_eq!(t, c.trust);
        assert_eq!(s, c.stress);
        for _ in 0..1000 {
            c.tick(0.05, 500., 0.);
        }
        assert!(c.stress < s);
    }
    #[test]
    fn bounded_history_roundtrip() {
        let mut c = Care::new();
        for _ in 0..12000 {
            c.tick(0.2, 200., 0.);
        }
        c.fed();
        assert!(c.history().len() <= HISTORY_LIMIT);
        let r = Care::restore(&c.serialize());
        assert_eq!(r.meals, c.meals);
        assert!((r.trust - c.trust).abs() < 0.002);
        assert!((r.hunger - c.hunger).abs() < 0.002);
        assert!(r.history().len() <= HISTORY_LIMIT);
        assert!(r.history().windows(2).all(|w| w[0].elapsed <= w[1].elapsed));
    }
    #[test]
    fn malformed_or_nonfinite_data_is_bounded() {
        for invalid in [
            "",
            "junk",
            "silkdesk-care-v1\nNaN,-500,999,1,2\n",
            "silkdesk-care-v1\n42,55,14,0,NaN",
        ] {
            let c = Care::restore(invalid);
            assert!(
                c.trust.is_finite()
                    && (0.0..=100.).contains(&c.hunger)
                    && (0.0..=100.).contains(&c.stress)
            );
        }
    }
}

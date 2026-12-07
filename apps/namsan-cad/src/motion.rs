//! View motion that outlives the finger: the fling's glide, the double-tap zoom tween, the zoom
//! limit and the frame-time statistics. Pure, so the numbers are unit tested on the desktop.

use egui::{Pos2, Vec2};

/// Fling deceleration: the speed falls by `e` every `1 / FRICTION` seconds (0.2 s), so a
/// swipe glides a few hundred points and stops without lingering.
const FRICTION: f32 = 5.0;
/// A glide slower than this (points per second) is over.
const STOP_SPEED: f32 = 20.0;
/// The fastest glide start, so a wild flick cannot throw the drawing away.
const MAX_SPEED: f32 = 6000.0;

/// A decelerating glide from a release velocity.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    v: Vec2,
}

impl Glide {
    pub fn new(v: Vec2) -> Self {
        let speed = v.length();
        Self { v: if speed > MAX_SPEED { v * (MAX_SPEED / speed) } else { v } }
    }

    /// Advance `dt` seconds: the distance covered, or `None` once it has stopped. Exact for any
    /// step size (the closed form of an exponential decay), so frame hitches do not change the
    /// total distance.
    pub fn step(&mut self, dt: f32) -> Option<Vec2> {
        if self.v.length() < STOP_SPEED || dt <= 0.0 {
            return None;
        }
        let decay = (-FRICTION * dt).exp();
        let moved = self.v * ((1.0 - decay) / FRICTION);
        self.v *= decay;
        Some(moved)
    }
}

/// A zoom that eases out over a short time, keeping the point under `focus` fixed.
#[derive(Clone, Copy, Debug)]
pub struct ZoomTween {
    total: f32,
    pub focus: Pos2,
    elapsed: f32,
    duration: f32,
}

/// Double-tap and two-finger-tap zoom time, seconds (spec: 150 to 200 ms).
pub const TWEEN_SECS: f32 = 0.18;

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

impl ZoomTween {
    pub fn new(total_factor: f32, focus: Pos2, duration: f32) -> Self {
        Self { total: total_factor, focus, elapsed: 0.0, duration: duration.max(1e-3) }
    }

    /// Advance `dt` seconds: the zoom factor to apply now and whether the tween is finished.
    /// The factors of all steps multiply to exactly the total.
    pub fn step(&mut self, dt: f32) -> (f32, bool) {
        let before = ease_out(self.elapsed / self.duration);
        self.elapsed += dt.max(0.0);
        let after = ease_out(self.elapsed / self.duration);
        (self.total.powf(after - before), self.elapsed >= self.duration)
    }
}

/// `factor` limited so the view height (drawing units) stays within `[min_height, max_height]`.
/// A factor that cannot be applied at all (the view is at the limit already) is 1.
pub fn limit_factor(height: f64, factor: f64, min_height: f64, max_height: f64) -> f64 {
    if !(factor.is_finite() && factor > 0.0 && height.is_finite() && height > 0.0) {
        return 1.0;
    }
    let wanted = (height / factor).clamp(min_height.min(max_height), max_height.max(min_height));
    height / wanted
}

/// Frame-interval statistics while the view is moving (the debug build logs them).
#[derive(Default, Debug)]
pub struct FrameStats {
    count: u32,
    total: f64,
    worst: f64,
}

impl FrameStats {
    pub fn add(&mut self, dt: f64) {
        self.count += 1;
        self.total += dt;
        self.worst = self.worst.max(dt);
    }

    /// `(frames, average ms, worst ms)`, then starts over; `None` when nothing was recorded.
    pub fn take(&mut self) -> Option<(u32, f64, f64)> {
        let out = (self.count > 0).then(|| (self.count, self.total / f64::from(self.count) * 1e3, self.worst * 1e3));
        *self = Self::default();
        out
    }
}

#[cfg(test)]
mod tests {
    use egui::{pos2, vec2};

    use super::*;

    fn glide_distance(step: f32) -> f32 {
        let mut g = Glide::new(vec2(1000.0, 0.0));
        let mut total = 0.0;
        while let Some(d) = g.step(step) {
            total += d.x;
        }
        total
    }

    #[test]
    fn a_glide_decelerates_and_ends() {
        let mut g = Glide::new(vec2(0.0, 800.0));
        let (a, b) = (g.step(0.016).map(|d| d.y), g.step(0.016).map(|d| d.y));
        assert!(a > b && b.is_some());
        let mut n = 0;
        while g.step(0.016).is_some() {
            n += 1;
            assert!(n < 600, "never stops");
        }
    }

    #[test]
    fn glide_distance_does_not_depend_on_the_frame_rate() {
        let (a, b) = (glide_distance(1.0 / 60.0), glide_distance(1.0 / 20.0));
        assert!((a - b).abs() / a < 0.1, "{a} vs {b}");
    }

    #[test]
    fn a_wild_flick_is_capped() {
        let mut g = Glide::new(vec2(1.0e6, 0.0));
        assert!(g.step(0.016).is_some_and(|d| d.x < 200.0));
    }

    #[test]
    fn a_tween_applies_exactly_its_total_in_time() {
        let mut t = ZoomTween::new(2.0, pos2(0.0, 0.0), TWEEN_SECS);
        let (mut product, mut frames) = (1.0_f32, 0);
        loop {
            let (f, done) = t.step(1.0 / 60.0);
            product *= f;
            frames += 1;
            if done {
                break;
            }
        }
        assert!((product - 2.0).abs() < 1e-4, "{product}");
        assert!((9..=12).contains(&frames), "{frames}");
    }

    #[test]
    fn a_tween_starts_fast_and_eases_out() {
        let mut t = ZoomTween::new(2.0, pos2(0.0, 0.0), 0.2);
        let (first, _) = t.step(0.05);
        t.step(0.1);
        let (last, _) = t.step(0.05);
        assert!(first > last && last >= 1.0);
    }

    #[test]
    fn zoom_is_limited_at_both_ends() {
        assert!((limit_factor(100.0, 1000.0, 1.0, 1000.0) - 100.0).abs() < 1e-9);
        assert!((limit_factor(100.0, 0.001, 1.0, 1000.0) - 0.1).abs() < 1e-9);
        assert_eq!(limit_factor(1.0, 5.0, 1.0, 1000.0), 1.0);
        assert_eq!(limit_factor(100.0, f64::NAN, 1.0, 1000.0), 1.0);
    }

    #[test]
    fn frame_stats_average_and_reset() {
        let mut s = FrameStats::default();
        assert!(s.take().is_none());
        s.add(0.010);
        s.add(0.030);
        let (n, avg, worst) = s.take().unwrap_or_default();
        assert_eq!(n, 2);
        assert!((avg - 20.0).abs() < 1e-6 && (worst - 30.0).abs() < 1e-6);
        assert!(s.take().is_none());
    }
}

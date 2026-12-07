//! System-bar and display-cutout insets, in physical pixels. The Java side measures them
//! (`MainActivity`) and stores them here; the UI reads them every frame and converts to points.

use std::sync::atomic::{AtomicI32, Ordering};

static LEFT: AtomicI32 = AtomicI32::new(0);
static TOP: AtomicI32 = AtomicI32::new(0);
static RIGHT: AtomicI32 = AtomicI32::new(0);
static BOTTOM: AtomicI32 = AtomicI32::new(0);
static IME: AtomicI32 = AtomicI32::new(0);

/// Insets on each edge. Pixels as stored, points after [`Insets::to_points`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    /// Height of the on-screen keyboard from the bottom edge (0 when hidden); it includes the
    /// navigation bar, so sheets rise by `ime - bottom` at most.
    pub ime: f32,
}

impl Insets {
    /// The insets Java last reported (all zero before the first report).
    pub fn current_px() -> Self {
        Self {
            left: LEFT.load(Ordering::Relaxed) as f32,
            top: TOP.load(Ordering::Relaxed) as f32,
            right: RIGHT.load(Ordering::Relaxed) as f32,
            bottom: BOTTOM.load(Ordering::Relaxed) as f32,
            ime: IME.load(Ordering::Relaxed) as f32,
        }
    }

    /// Pixels to egui points. A non-positive or non-finite scale leaves them unchanged.
    pub fn to_points(self, pixels_per_point: f32) -> Self {
        if !pixels_per_point.is_finite() || pixels_per_point <= 0.0 {
            return self;
        }
        Self {
            left: self.left / pixels_per_point,
            top: self.top / pixels_per_point,
            right: self.right / pixels_per_point,
            bottom: self.bottom / pixels_per_point,
            ime: self.ime / pixels_per_point,
        }
    }
}

/// Store the keyboard height in pixels.
pub fn set_ime_px(bottom: i32) {
    IME.store(bottom.max(0), Ordering::Relaxed);
}

/// Store the insets (negative values, which a platform should not send, count as zero).
pub fn set_px(left: i32, top: i32, right: i32, bottom: i32) {
    LEFT.store(left.max(0), Ordering::Relaxed);
    TOP.store(top.max(0), Ordering::Relaxed);
    RIGHT.store(right.max(0), Ordering::Relaxed);
    BOTTOM.store(bottom.max(0), Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_are_smaller_than_pixels_on_a_dense_screen() {
        let p = Insets { left: 0.0, top: 126.0, right: 0.0, bottom: 63.0, ime: 0.0 }.to_points(2.625);
        assert!(p.top < 126.0 && p.top > 0.0);
        assert!(p.bottom < p.top);
    }

    #[test]
    fn bad_scale_is_ignored() {
        let i = Insets { left: 1.0, top: 2.0, right: 3.0, bottom: 4.0, ime: 5.0 };
        assert_eq!(i.to_points(0.0), i);
        assert_eq!(i.to_points(f32::NAN), i);
    }

    #[test]
    fn negative_reports_clamp_to_zero() {
        set_px(-5, 10, -1, 20);
        let c = Insets::current_px();
        assert_eq!((c.left, c.top, c.right, c.bottom), (0.0, 10.0, 0.0, 20.0));
        set_px(0, 0, 0, 0);
    }
}

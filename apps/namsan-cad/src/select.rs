//! Tap to select: which object a tap picks, with the 24dp finger aperture and the cycling
//! through overlapping objects when the same spot is tapped again.

use cadcraft_engine::doc::Handle;
use cadcraft_engine::select::pick_all_in;
use cadcraft_geom::Bounds2;
use cadcraft_ui_egui::CadApp;
use egui::{Pos2, Rect};

use crate::touch::xf;

/// The finger's reach: the pick aperture in dp.
pub const APERTURE_DP: f32 = 24.0;
/// Most objects a tap looks at. On a fully zoomed-out huge drawing 24dp covers thousands of
/// objects and checking each takes a noticeable time, so the reach narrows (halving, to at least
/// an eighth of itself, see [`MIN_REACH`]) until the area holds at most this many.
pub const MAX_CANDIDATES: usize = 2000;
/// The reach never narrows below this share of the finger's aperture.
pub const MIN_REACH: f64 = 1.0 / 8.0;

/// The aperture to pick with: `base`, halved while `fits(aperture)` says too many objects lie
/// within it, down to `base * MIN_REACH`.
pub fn limited_aperture(base: f64, mut fits: impl FnMut(f64) -> bool) -> f64 {
    let mut a = base;
    while a > base * MIN_REACH * 1.001 && !fits(a) {
        a *= 0.5;
    }
    a
}

/// The object to select among `candidates` (nearest first) given the current selection: the
/// first one, or, when the selection is exactly one of them, the next (wrapping), so tapping the
/// same spot again steps through the overlapping objects. `None` for no candidates.
pub fn next_pick(candidates: &[Handle], current: &[Handle]) -> Option<Handle> {
    let first = *candidates.first()?;
    if let [only] = current
        && let Some(i) = candidates.iter().position(|h| h == only)
    {
        return Some(candidates[(i + 1) % candidates.len()]);
    }
    Some(first)
}

/// Apply a tap at `at` (screen points inside the canvas `rect`): select what is under the
/// finger, or clear the selection on an empty spot. Returns whether anything is selected after.
pub fn tap(app: &mut CadApp, rect: Rect, at: Pos2) -> bool {
    let Some((_, xf)) = xf(app, rect) else { return false };
    let started = std::time::Instant::now();
    let base = f64::from(APERTURE_DP) / xf.scale.max(1e-12);
    let p = xf.to_world(at);
    let cands = match app.session.doc() {
        Ok(d) => {
            let space = app.session.space();
            // The spatial index counts what lies near the tap cheaply; a drawing too small to
            // index is small enough to scan whole.
            let index = cadcraft_engine::spatial::index(d, &space);
            let aperture = limited_aperture(base, |a| {
                let probe = Bounds2::new(p, p).expand(a).expand(a);
                index.as_ref().is_none_or(|ix| ix.query_at_most(&probe, true, MAX_CANDIDATES).is_none_or(|r| r.is_some()))
            });
            let mut c = pick_all_in(d, &space, app.session.viewport_frozen(), p, aperture);
            c.truncate(MAX_CANDIDATES);
            c
        }
        Err(_) => Vec::new(),
    };
    let pick = next_pick(&cands, &app.session.selection());
    app.session.set_selection(pick.into_iter().collect());
    let ms = started.elapsed().as_secs_f64() * 1000.0;
    if ms > 20.0 {
        log::info!("tap pick took {ms:.0} ms ({} candidates)", cands.len());
    }
    pick.is_some()
}

/// Clear the selection.
pub fn clear(app: &mut CadApp) {
    app.session.set_selection(Vec::new());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(n: u64) -> Handle {
        Handle(n)
    }

    #[test]
    fn nothing_under_the_finger_picks_nothing() {
        assert_eq!(next_pick(&[], &[h(1)]), None);
    }

    #[test]
    fn a_fresh_tap_picks_the_nearest() {
        assert_eq!(next_pick(&[h(5), h(6)], &[]), Some(h(5)));
        assert_eq!(next_pick(&[h(5), h(6)], &[h(9)]), Some(h(5)));
        assert_eq!(next_pick(&[h(5), h(6)], &[h(5), h(9)]), Some(h(5)));
    }

    #[test]
    fn tapping_again_steps_through_the_overlap_and_wraps() {
        let c = [h(5), h(6), h(7)];
        assert_eq!(next_pick(&c, &[h(5)]), Some(h(6)));
        assert_eq!(next_pick(&c, &[h(6)]), Some(h(7)));
        assert_eq!(next_pick(&c, &[h(7)]), Some(h(5)));
    }

    #[test]
    fn a_crowded_tap_narrows_its_reach_but_never_below_the_floor() {
        // 24 -> 12 -> 6 -> 3: three checks, the last size reached is the floor.
        let mut calls = 0;
        let a = limited_aperture(24.0, |a| {
            calls += 1;
            a <= 3.0
        });
        assert_eq!((a, calls), (3.0, 3));
        // Never fits: stops at the floor (an eighth of the base).
        assert_eq!(limited_aperture(24.0, |_| false), 3.0);
        // Fits at once: untouched.
        assert_eq!(limited_aperture(24.0, |_| true), 24.0);
    }

    #[test]
    fn a_single_object_stays_selected() {
        assert_eq!(next_pick(&[h(5)], &[h(5)]), Some(h(5)));
    }
}

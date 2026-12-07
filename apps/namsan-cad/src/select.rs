//! Tap to select: which object a tap picks, with the 24dp finger aperture and the cycling
//! through overlapping objects when the same spot is tapped again.

use cadcraft_engine::doc::Handle;
use cadcraft_engine::select::pick_all_in;
use cadcraft_ui_egui::CadApp;
use egui::{Pos2, Rect};

use crate::touch::xf;

/// The finger's reach: the pick aperture in dp.
pub const APERTURE_DP: f32 = 24.0;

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
    let aperture = f64::from(APERTURE_DP) / xf.scale.max(1e-12);
    let p = xf.to_world(at);
    let cands = match app.session.doc() {
        Ok(d) => pick_all_in(d, &app.session.space(), app.session.viewport_frozen(), p, aperture),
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
    fn a_single_object_stays_selected() {
        assert_eq!(next_pick(&[h(5)], &[h(5)]), Some(h(5)));
    }
}

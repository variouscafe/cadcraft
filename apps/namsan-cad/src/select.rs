//! Tap to select: which object a tap picks, with the 24dp finger aperture and the cycling
//! through overlapping objects when the same spot is tapped again.

use cadcraft_engine::doc::{Drawing, Entity, EntityKind, Handle};
use cadcraft_engine::select::{entity_distance, pick_all_in};
use cadcraft_geom::{Bounds2, Line, Vec2};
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

/// How far `p` is from what `e` actually draws. A dimension or multileader is not measured by
/// the engine's pick test, which also hits along the rectangle around the whole object: that
/// rectangle of a long dimension runs through the middle of a plan, so a tap in a room found the
/// dimension. Here they are measured by their own lines, arrowheads and text strokes.
pub fn geometry_distance(d: &Drawing, e: &Entity, frozen: &[String], p: Vec2, tol: f64) -> f64 {
    if !matches!(e.kind, EntityKind::Dimension(_) | EntityKind::MLeader(_)) {
        return entity_distance(d, e, p, tol);
    }
    let opts = cadcraft_render::Options { tolerance: tol, linetypes: false, ..Default::default() };
    let list = cadcraft_render::build_entities_in_viewport(d, std::iter::once(e), &opts, frozen);
    let mut best = f64::INFINITY;
    for prim in &list.prims {
        if !matches!(prim.kind, cadcraft_render::Kind::Polyline | cadcraft_render::Kind::Tris) {
            continue;
        }
        let pts = list.points(prim);
        let near = if pts.len() == 1 {
            pts.first().map_or(f64::INFINITY, |q| q.dist(p))
        } else if matches!(prim.kind, cadcraft_render::Kind::Tris) {
            // Triangle sides (three points each): arrowheads.
            pts.as_chunks::<3>().0.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).map(|(a, b)| Line::new(a, b).dist(p)).fold(f64::INFINITY, f64::min)
        } else {
            pts.windows(2).map(|w| Line::new(w[0], w[1]).dist(p)).fold(f64::INFINITY, f64::min)
        };
        best = best.min(near);
    }
    best
}

/// `cands` (topmost first, from the engine) re-ordered nearest first by the distance of their
/// real geometry, dropping those not within `aperture`: the engine picks the topmost object in
/// reach, however far, so a dimension drawn last won over the wall under the finger. Equal
/// distances keep their draw order (topmost first). `dist` gives an object's distance.
pub fn nearest_first(cands: Vec<Handle>, aperture: f64, mut dist: impl FnMut(Handle) -> f64) -> Vec<Handle> {
    let mut v: Vec<(f64, Handle)> = cands.into_iter().map(|h| (dist(h), h)).filter(|(d, _)| *d <= aperture).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v.into_iter().map(|(_, h)| h).collect()
}

/// The objects within `aperture` of the world point `p`, nearest first ([`nearest_first`]).
pub fn candidates_at(d: &Drawing, space: &cadcraft_engine::doc::Space, frozen: &[String], p: Vec2, aperture: f64) -> Vec<Handle> {
    let mut c = pick_all_in(d, space, frozen, p, aperture);
    c.truncate(MAX_CANDIDATES);
    nearest_first(c, aperture, |h| d.entity(h).map_or(f64::INFINITY, |e| geometry_distance(d, e, frozen, p, aperture / 4.0)))
}

/// The object to select among `candidates` ([`nearest_first`]) given the current selection: the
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
            candidates_at(d, &space, app.session.viewport_frozen(), p, aperture)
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
    fn the_nearest_wins_over_the_topmost_and_far_ones_are_dropped() {
        // Topmost first from the engine: 5 is on top but far, 6 is close, 7 is out of reach.
        let d = |hd: Handle| match hd.0 {
            5 => 40.0,
            6 => 3.0,
            _ => 90.0,
        };
        assert_eq!(nearest_first(vec![h(5), h(6), h(7)], 60.0, d), vec![h(6), h(5)]);
        assert!(nearest_first(vec![h(7)], 60.0, d).is_empty());
    }

    #[test]
    fn equal_distances_keep_the_draw_order() {
        assert_eq!(nearest_first(vec![h(9), h(4), h(2)], 10.0, |_| 0.0), vec![h(9), h(4), h(2)]);
    }

    #[test]
    fn a_single_object_stays_selected() {
        assert_eq!(next_pick(&[h(5)], &[h(5)]), Some(h(5)));
    }
}

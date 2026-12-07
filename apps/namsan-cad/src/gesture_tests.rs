use egui::{Vec2, pos2};

use super::*;

fn ev(id: u64, phase: Phase, x: f32, y: f32, time: f64) -> TouchInput {
    TouchInput { id, phase, pos: pos2(x, y), time }
}

fn feed(r: &mut Recognizer, events: &[TouchInput]) -> Vec<Gesture> {
    events.iter().flat_map(|e| r.update(*e)).collect()
}

fn pan_sum(g: &[Gesture]) -> Vec2 {
    g.iter().fold(Vec2::ZERO, |a, g| if let Gesture::Pan(d) = g { a + *d } else { a })
}

fn zoom_product(g: &[Gesture]) -> f32 {
    g.iter().fold(1.0, |a, g| if let Gesture::Zoom { factor, .. } = g { a * factor } else { a })
}

#[test]
fn a_short_still_touch_is_a_tap() {
    let mut r = Recognizer::default();
    let g = feed(&mut r, &[ev(0, Phase::Start, 100.0, 100.0, 0.0), ev(0, Phase::End, 100.0, 100.0, 0.1)]);
    assert_eq!(g, vec![Gesture::Tap(pos2(100.0, 100.0))]);
    assert!(!r.touching());
}

#[test]
fn a_tap_with_jitter_inside_the_slop_is_still_a_tap() {
    let mut r = Recognizer::default();
    let g = feed(&mut r, &[ev(0, Phase::Start, 100.0, 100.0, 0.0), ev(0, Phase::Move, 105.0, 103.0, 0.05), ev(0, Phase::End, 105.0, 103.0, 0.1)]);
    assert!(matches!(g[..], [Gesture::Tap(_)]), "{g:?}");
}

#[test]
fn a_slow_press_is_no_tap() {
    let mut r = Recognizer::default();
    // Released after the tap time but before the long press would have fired (no tick).
    let g = feed(&mut r, &[ev(0, Phase::Start, 10.0, 10.0, 0.0), ev(0, Phase::End, 10.0, 10.0, 0.35)]);
    assert!(g.is_empty(), "{g:?}");
}

#[test]
fn tap_time_boundary() {
    let mut r = Recognizer::default();
    let ok = feed(&mut r, &[ev(0, Phase::Start, 10.0, 10.0, 0.0), ev(0, Phase::End, 10.0, 10.0, 0.3)]);
    assert_eq!(ok.len(), 1);
    let mut r = Recognizer::default();
    let late = feed(&mut r, &[ev(0, Phase::Start, 10.0, 10.0, 0.0), ev(0, Phase::End, 10.0, 10.0, 0.31)]);
    assert!(late.is_empty());
}

#[test]
fn moving_past_the_slop_pans_by_the_whole_travel() {
    let mut r = Recognizer::default();
    let g = feed(&mut r, &[ev(0, Phase::Start, 100.0, 100.0, 0.0), ev(0, Phase::Move, 130.0, 100.0, 0.05), ev(0, Phase::Move, 150.0, 110.0, 0.1)]);
    assert_eq!(pan_sum(&g), Vec2::new(50.0, 10.0));
    assert!(!g.iter().any(|g| matches!(g, Gesture::Tap(_))));
}

#[test]
fn slop_boundary_does_not_pan_yet() {
    let mut r = Recognizer::default();
    assert!(feed(&mut r, &[ev(0, Phase::Start, 0.0, 0.0, 0.0), ev(0, Phase::Move, 8.0, 0.0, 0.01)]).is_empty());
    assert!(!feed(&mut r, &[ev(0, Phase::Move, 8.5, 0.0, 0.02)]).is_empty());
}

#[test]
fn a_fast_release_flings_along_the_motion() {
    let mut r = Recognizer::default();
    let mut g = feed(&mut r, &[ev(0, Phase::Start, 0.0, 100.0, 0.0)]);
    for i in 1..=10 {
        g.extend(r.update(ev(0, Phase::Move, 10.0 * i as f32, 100.0, 0.016 * i as f64)));
    }
    g.extend(r.update(ev(0, Phase::End, 100.0, 100.0, 0.17)));
    let Some(Gesture::Fling(v)) = g.last().copied() else { panic!("no fling: {g:?}") };
    assert!(v.x > 400.0 && v.y.abs() < 1.0, "{v:?}");
}

#[test]
fn stopping_before_the_release_gives_no_fling() {
    let mut r = Recognizer::default();
    let g = feed(&mut r, &[ev(0, Phase::Start, 0.0, 0.0, 0.0), ev(0, Phase::Move, 100.0, 0.0, 0.05), ev(0, Phase::End, 100.0, 0.0, 0.5)]);
    assert!(!g.iter().any(|g| matches!(g, Gesture::Fling(_))), "{g:?}");
}

#[test]
fn a_slow_drag_gives_no_fling() {
    let mut r = Recognizer::default();
    let g = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 0.0, 0.0, 0.0),
            ev(0, Phase::Move, 20.0, 0.0, 0.5),
            ev(0, Phase::Move, 21.0, 0.0, 0.6),
            ev(0, Phase::End, 21.5, 0.0, 0.65),
        ],
    );
    assert!(!g.iter().any(|g| matches!(g, Gesture::Fling(_))), "{g:?}");
}

#[test]
fn two_quick_taps_make_a_double_tap_after_their_taps() {
    let mut r = Recognizer::default();
    let g = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 50.0, 50.0, 0.0),
            ev(0, Phase::End, 50.0, 50.0, 0.08),
            ev(0, Phase::Start, 60.0, 55.0, 0.25),
            ev(0, Phase::End, 60.0, 55.0, 0.33),
        ],
    );
    assert!(matches!(g[..], [Gesture::Tap(_), Gesture::Tap(_), Gesture::DoubleTap(_)]), "{g:?}");
}

#[test]
fn double_tap_gap_and_distance_limits() {
    let mut r = Recognizer::default();
    let slow = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 50.0, 50.0, 0.0),
            ev(0, Phase::End, 50.0, 50.0, 0.05),
            ev(0, Phase::Start, 50.0, 50.0, 0.4),
            ev(0, Phase::End, 50.0, 50.0, 0.45),
        ],
    );
    assert!(!slow.iter().any(|g| matches!(g, Gesture::DoubleTap(_))));
    let mut r = Recognizer::default();
    let far = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 50.0, 50.0, 0.0),
            ev(0, Phase::End, 50.0, 50.0, 0.05),
            ev(0, Phase::Start, 120.0, 50.0, 0.2),
            ev(0, Phase::End, 120.0, 50.0, 0.25),
        ],
    );
    assert!(!far.iter().any(|g| matches!(g, Gesture::DoubleTap(_))));
}

#[test]
fn a_third_tap_does_not_chain_into_a_second_double_tap() {
    let mut r = Recognizer::default();
    let mut doubles = 0;
    for k in 0..3 {
        let t = f64::from(k) * 0.2;
        let g = feed(&mut r, &[ev(0, Phase::Start, 50.0, 50.0, t), ev(0, Phase::End, 50.0, 50.0, t + 0.05)]);
        doubles += g.iter().filter(|g| matches!(g, Gesture::DoubleTap(_))).count();
    }
    assert_eq!(doubles, 1);
}

#[test]
fn holding_still_becomes_a_long_press_once() {
    let mut r = Recognizer::default();
    r.update(ev(0, Phase::Start, 30.0, 30.0, 0.0));
    assert_eq!(r.next_deadline(), Some(0.5));
    assert!(r.tick(0.49).is_empty());
    assert_eq!(r.tick(0.5), vec![Gesture::LongPress(pos2(30.0, 30.0))]);
    assert!(r.tick(0.9).is_empty());
    // Lifting after a long press is not a tap.
    assert!(r.update(ev(0, Phase::End, 30.0, 30.0, 1.0)).is_empty());
}

#[test]
fn moving_cancels_the_long_press() {
    let mut r = Recognizer::default();
    r.update(ev(0, Phase::Start, 30.0, 30.0, 0.0));
    r.update(ev(0, Phase::Move, 80.0, 30.0, 0.1));
    assert!(r.tick(0.6).is_empty());
    assert_eq!(r.next_deadline(), None);
}

#[test]
fn pinching_apart_zooms_in_about_the_midpoint() {
    let mut r = Recognizer::default();
    let g = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 100.0, 200.0, 0.0),
            ev(1, Phase::Start, 200.0, 200.0, 0.0),
            ev(0, Phase::Move, 50.0, 200.0, 0.1),
            ev(1, Phase::Move, 250.0, 200.0, 0.1),
        ],
    );
    let z = zoom_product(&g);
    assert!((z - 2.0).abs() < 1e-3, "{z}");
    let Some(Gesture::Zoom { focus, .. }) = g.iter().rev().find(|g| matches!(g, Gesture::Zoom { .. })).copied() else { panic!() };
    assert!((focus - pos2(150.0, 200.0)).length() < 1e-3);
    // The midpoint did not move: no net pan.
    assert!(pan_sum(&g).length() < 1e-3);
}

#[test]
fn pinching_together_zooms_out() {
    let mut r = Recognizer::default();
    let g = feed(&mut r, &[ev(0, Phase::Start, 0.0, 0.0, 0.0), ev(1, Phase::Start, 200.0, 0.0, 0.0), ev(1, Phase::Move, 100.0, 0.0, 0.1)]);
    assert!(zoom_product(&g) < 1.0);
}

#[test]
fn two_fingers_moving_together_pan_without_zoom() {
    let mut r = Recognizer::default();
    let g = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 100.0, 100.0, 0.0),
            ev(1, Phase::Start, 200.0, 100.0, 0.0),
            ev(0, Phase::Move, 100.0, 160.0, 0.1),
            ev(1, Phase::Move, 200.0, 160.0, 0.1),
        ],
    );
    assert!((pan_sum(&g) - Vec2::new(0.0, 60.0)).length() < 1e-3, "{:?}", pan_sum(&g));
    assert!((zoom_product(&g) - 1.0).abs() < 0.5, "pure translation changes the distance only transiently");
}

#[test]
fn two_fingers_that_touch_and_lift_are_a_two_finger_tap() {
    let mut r = Recognizer::default();
    let g = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 100.0, 100.0, 0.0),
            ev(1, Phase::Start, 200.0, 100.0, 0.02),
            ev(0, Phase::End, 100.0, 100.0, 0.1),
            ev(1, Phase::End, 200.0, 100.0, 0.12),
        ],
    );
    assert_eq!(g, vec![Gesture::TwoFingerTap(pos2(150.0, 100.0))]);
}

#[test]
fn two_finger_touch_with_a_little_jitter_is_still_a_tap_without_panning() {
    let mut r = Recognizer::default();
    let g = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 100.0, 100.0, 0.0),
            ev(1, Phase::Start, 200.0, 100.0, 0.0),
            ev(0, Phase::Move, 103.0, 101.0, 0.05),
            ev(0, Phase::End, 103.0, 101.0, 0.1),
            ev(1, Phase::End, 200.0, 100.0, 0.1),
        ],
    );
    assert!(matches!(g[..], [Gesture::TwoFingerTap(_)]), "{g:?}");
}

#[test]
fn a_long_two_finger_hold_is_no_tap() {
    let mut r = Recognizer::default();
    let g = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 100.0, 100.0, 0.0),
            ev(1, Phase::Start, 200.0, 100.0, 0.0),
            ev(0, Phase::End, 100.0, 100.0, 0.6),
            ev(1, Phase::End, 200.0, 100.0, 0.6),
        ],
    );
    assert!(g.is_empty(), "{g:?}");
}

#[test]
fn going_from_one_finger_to_two_and_back_does_not_jump() {
    let mut r = Recognizer::default();
    let mut g = feed(&mut r, &[ev(0, Phase::Start, 100.0, 100.0, 0.0), ev(0, Phase::Move, 140.0, 100.0, 0.1)]);
    assert_eq!(pan_sum(&g), Vec2::new(40.0, 0.0));
    // The second finger lands far away: nothing happens by itself.
    g = feed(&mut r, &[ev(1, Phase::Start, 300.0, 300.0, 0.2)]);
    assert!(g.is_empty());
    // It lifts again: the first finger carries on from where it is, with no jump.
    g = feed(&mut r, &[ev(1, Phase::End, 300.0, 300.0, 0.3), ev(0, Phase::Move, 150.0, 100.0, 0.35)]);
    assert_eq!(pan_sum(&g), Vec2::new(10.0, 0.0), "{g:?}");
}

#[test]
fn lifting_one_pinch_finger_does_not_fling_or_tap() {
    let mut r = Recognizer::default();
    let g = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 100.0, 100.0, 0.0),
            ev(1, Phase::Start, 200.0, 100.0, 0.0),
            ev(1, Phase::Move, 300.0, 100.0, 0.2),
            ev(1, Phase::End, 300.0, 100.0, 0.3),
            ev(0, Phase::End, 100.0, 100.0, 0.4),
        ],
    );
    assert!(!g.iter().any(|g| matches!(g, Gesture::Tap(_) | Gesture::Fling(_) | Gesture::TwoFingerTap(_))), "{g:?}");
    assert!(!r.touching());
}

#[test]
fn cancel_drops_everything_without_tap_or_fling() {
    let mut r = Recognizer::default();
    let g = feed(&mut r, &[ev(0, Phase::Start, 0.0, 0.0, 0.0), ev(0, Phase::Move, 100.0, 0.0, 0.05), ev(0, Phase::Cancel, 100.0, 0.0, 0.06)]);
    assert!(!g.iter().any(|g| matches!(g, Gesture::Fling(_) | Gesture::Tap(_))));
    assert!(!r.touching());
    let g = feed(&mut r, &[ev(0, Phase::Start, 5.0, 5.0, 1.0), ev(0, Phase::Cancel, 5.0, 5.0, 1.05)]);
    assert!(g.is_empty());
}

#[test]
fn a_repeated_start_of_a_finger_that_is_down_is_ignored() {
    let mut r = Recognizer::default();
    let g = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 10.0, 10.0, 0.0),
            ev(0, Phase::Start, 10.0, 10.0, 0.0),
            ev(0, Phase::End, 10.0, 10.0, 0.05),
            ev(0, Phase::End, 10.0, 10.0, 0.05),
        ],
    );
    assert_eq!(g.len(), 1, "{g:?}");
}

#[test]
fn the_same_tap_delivered_twice_is_one_tap_not_a_double_tap() {
    let mut r = Recognizer::default();
    let g = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 10.0, 10.0, 0.0),
            ev(0, Phase::End, 10.0, 10.0, 0.05),
            // The duplicate sequence (a pointer event echo) arrives at the same instant.
            ev(0, Phase::Start, 10.0, 10.0, 0.05),
            ev(0, Phase::End, 10.0, 10.0, 0.05),
        ],
    );
    assert_eq!(g, vec![Gesture::Tap(pos2(10.0, 10.0))]);
}

#[test]
fn unknown_moves_and_ends_and_a_third_finger_are_ignored() {
    let mut r = Recognizer::default();
    assert!(feed(&mut r, &[ev(7, Phase::Move, 1.0, 1.0, 0.0), ev(7, Phase::End, 1.0, 1.0, 0.0)]).is_empty());
    feed(&mut r, &[ev(0, Phase::Start, 0.0, 0.0, 0.1), ev(1, Phase::Start, 100.0, 0.0, 0.1), ev(2, Phase::Start, 500.0, 500.0, 0.1)]);
    // The ignored third finger moving changes nothing.
    assert!(r.update(ev(2, Phase::Move, 0.0, 0.0, 0.2)).is_empty());
    assert!(r.touching());
}

#[test]
fn a_zero_distance_pinch_does_not_make_nan() {
    let mut r = Recognizer::default();
    let g = feed(
        &mut r,
        &[
            ev(0, Phase::Start, 100.0, 100.0, 0.0),
            ev(1, Phase::Start, 100.0, 100.0, 0.0),
            ev(0, Phase::Move, 60.0, 100.0, 0.1),
            ev(0, Phase::Move, 20.0, 100.0, 0.2),
        ],
    );
    for g in g {
        if let Gesture::Zoom { factor, focus } = g {
            assert!(factor.is_finite() && focus.x.is_finite());
        }
    }
}

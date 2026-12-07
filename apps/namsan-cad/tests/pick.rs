//! What a tap picks on the sample plan: the object whose drawn geometry is nearest, never a
//! dimension through its bounding rectangle (M6b).

use cadcraft_engine::Session;
use cadcraft_engine::doc::Handle;
use cadcraft_engine::select::pick_all_in;
use cadcraft_geom::Vec2;
use namsan_cad::select::candidates_at;

/// The 24dp finger at the portrait fit of the sample on a 1080 px wide phone (about 0.056 px/unit).
const APERTURE: f64 = 63.0 / 0.056;

fn open() -> Session {
    namsan_cad::io_hooks::install();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/apartment.dxf");
    let file = cadcraft_engine::cmd::file::read_file(std::path::Path::new(path)).expect("read");
    let mut session = Session::new();
    session.finish_open(file).expect("open");
    session
}

fn kind(s: &Session, h: Handle) -> String {
    s.doc().expect("doc").entity(h).map(|e| e.kind.type_name().to_owned()).unwrap_or_default()
}

#[test]
fn a_tap_in_the_bed_picks_the_bed_not_a_dimension() {
    let s = open();
    let (d, space) = (s.doc().expect("doc"), s.space());
    let p = Vec2::new(10800.0, 6500.0);
    // The engine's own pick takes the topmost in reach: a dimension, by its bounding rectangle.
    let old = pick_all_in(d, &space, &[], p, APERTURE);
    assert_eq!(kind(&s, old[0]), "Dimension", "the old order put a dimension first");
    let c = candidates_at(d, &space, &[], p, APERTURE);
    assert_eq!(c.first().map(|h| h.hex()).as_deref(), Some("129"), "{:?}", c.iter().map(|h| h.hex()).collect::<Vec<_>>());
    assert!(c.iter().all(|h| kind(&s, *h) != "Dimension"));
}

#[test]
fn a_tap_beside_the_room_label_picks_the_label() {
    let s = open();
    let (d, space) = (s.doc().expect("doc"), s.space());
    let c = candidates_at(d, &space, &[], Vec2::new(3500.0, 4200.0), APERTURE);
    assert_eq!(c.first().map(|h| h.hex()).as_deref(), Some("12D"), "{:?}", c.iter().map(|h| h.hex()).collect::<Vec<_>>());
}

#[test]
fn a_far_dimension_is_not_picked_and_a_near_one_is() {
    let s = open();
    let (d, space) = (s.doc().expect("doc"), s.space());
    // Mid-room, far from everything drawn: nothing rather than a far object.
    assert!(candidates_at(d, &space, &[], Vec2::new(5000.0, 5600.0), 300.0).is_empty());
    // On the overall width dimension's own line.
    let c = candidates_at(d, &space, &[], Vec2::new(6000.0, -1050.0), 150.0);
    assert!(c.iter().any(|h| kind(&s, *h) == "Dimension"), "{c:?}");
}

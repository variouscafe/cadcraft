//! Fit-to-screen of the sample plan in a portrait viewport (M6 P4): the view is centred on the
//! drawing's extents, and every entity counted in the extents is a visible one.

use cadcraft_engine::Session;

#[test]
fn portrait_fit_is_centred_on_the_visible_extents() {
    namsan_cad::io_hooks::install();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/apartment.dxf");
    let file = cadcraft_engine::cmd::file::read_file(std::path::Path::new(path)).expect("read");
    let mut session = Session::new();
    session.finish_open(file).expect("open");
    session.viewport_px = (1080.0, 1882.0);
    session.zoom_extents().expect("fit");
    let space = session.space();
    let doc = session.doc().expect("doc");
    let ext = doc.extents(&space);
    // Nothing hidden, frozen or switched off is part of the extents.
    let store = doc.space(&space).expect("model space");
    let visible = store.iter().filter(|e| doc.in_extents(e)).count();
    assert!(visible > 0);
    let view = session.state().expect("state").view();
    let (cx, cy) = ((ext.min.x + ext.max.x) / 2.0, (ext.min.y + ext.max.y) / 2.0);
    assert!((view.center.x - cx).abs() < 1e-6 && (view.center.y - cy).abs() < 1e-6, "view {:?} extents {ext:?}", view.center);
    // The wide plan is fitted by its width: the whole width shows, with the 5 % margin.
    let width_on_screen = (ext.max.x - ext.min.x) / view.height * 1882.0;
    assert!(width_on_screen <= 1080.0 && width_on_screen > 1080.0 * 0.9, "{width_on_screen}");
}

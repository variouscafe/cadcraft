//! What the viewer's buttons, canvas taps and the back key do to the app and the UI state.

use cadcraft_ui_egui::CadApp;
use egui::{Pos2, Rect};

use super::sheet::Sheet;
use super::{Screen, UiState, layers, layouts, measure_bar};
use crate::back::{self, Back};
use crate::measure::Measure;
use crate::select;
use crate::touch::xf;

/// Open the layer sheet (or close it when it is showing).
pub fn toggle_layers(app: &mut CadApp, state: &mut UiState, now: f64) {
    if matches!(state.sheet, Some(Sheet::Layers(_))) && state.sheet_open() {
        return state.close_sheet(now);
    }
    end_measure(state);
    drop_info(app, state);
    state.open_sheet(Sheet::Layers(layers::load(app)));
}

pub fn toggle_layouts(app: &mut CadApp, state: &mut UiState, now: f64) {
    if matches!(state.sheet, Some(Sheet::Layouts(_))) && state.sheet_open() {
        return state.close_sheet(now);
    }
    end_measure(state);
    drop_info(app, state);
    state.open_sheet(Sheet::Layouts(layouts::load(app)));
}

/// Another sheet is about to replace the info sheet: the selection goes with it.
fn drop_info(app: &mut CadApp, state: &UiState) {
    if state.sheet.as_ref().is_some_and(Sheet::is_info) {
        select::clear(app);
    }
}

/// Open the More menu (measuring ends: the menu is modal).
pub fn open_more(state: &mut UiState) {
    end_measure(state);
    state.open_sheet(Sheet::More);
}

/// Start measuring (or stop, when already measuring). Measuring and selecting do not mix.
pub fn toggle_measure(app: &mut CadApp, state: &mut UiState) {
    if state.measure.active() {
        return end_measure(state);
    }
    select::clear(app);
    state.sheet = None;
    state.measure = Measure::First;
}

pub fn end_measure(state: &mut UiState) {
    state.measure = Measure::Off;
    state.measure_rect = None;
}

/// Close the drawing and go back to the start screen.
pub fn close_drawing(app: &mut CadApp, state: &mut UiState) {
    let index = app.session.active;
    if let Err(e) = app.run("close", serde_json::json!({ "index": index })) {
        log::warn!("closing the drawing failed: {e}");
    }
    state.screen = Screen::Start;
    state.resume.current = None;
    state.view_moved = false;
    state.partial_read = false;
    state.sheet = None;
    end_measure(state);
}

/// A tap comes first and a double tap's second tap follows within this many seconds.
const DOUBLE_TAP_SECS: f64 = 0.45;

/// What a tap changed, to put back when it was the start of a double tap.
pub struct TapUndo {
    selection: Vec<cadcraft_engine::doc::Handle>,
    info_open: bool,
    measure: Measure,
}

/// Taps on the canvas: place a measure point, or select (and show the info sheet), or clear.
/// A double tap zooms; the selection or measure point its first tap made is taken back.
pub fn taps(app: &mut CadApp, state: &mut UiState, rect: Rect, taps: &[Pos2], doubles: usize, now: f64) {
    for &at in taps {
        // The first tap of a possible double tap is the one to undo to.
        if state.tap_undo.as_ref().is_none_or(|(t, _)| now - t > DOUBLE_TAP_SECS) {
            let info_open = state.sheet_open() && matches!(state.sheet, Some(Sheet::Info));
            state.tap_undo = Some((now, TapUndo { selection: app.session.selection(), info_open, measure: state.measure }));
        }
        if state.measure.active() {
            if let Some((p, _)) = measure_bar::snap_at(app, rect, at) {
                state.measure = state.measure.place(p);
            }
            continue;
        }
        // A tap outside a panel sheet puts it away; it does not also select.
        if state.sheet_open() && state.sheet.as_ref().is_some_and(|s| !s.is_info()) {
            state.close_sheet(now);
            continue;
        }
        if select::tap(app, rect, at) {
            if !matches!(state.sheet, Some(Sheet::Info)) || !state.sheet_open() {
                state.open_sheet(Sheet::Info);
            }
        } else if matches!(state.sheet, Some(Sheet::Info)) {
            state.close_sheet(now);
        }
    }
    if doubles > 0 {
        undo_tap(app, state);
    }
}

/// Take back the selection or measure point of the tap(s) that began a double tap.
fn undo_tap(app: &mut CadApp, state: &mut UiState) {
    let Some((_, u)) = state.tap_undo.take() else { return };
    state.measure = u.measure;
    app.session.set_selection(u.selection);
    if !u.info_open && matches!(state.sheet, Some(Sheet::Info)) {
        state.sheet = None;
        state.sheet_rect = None;
    } else if u.info_open && !state.sheet_open() {
        state.open_sheet(Sheet::Info);
    }
}

/// What the next Back press would do.
pub fn back_layers(app: &CadApp, state: &UiState) -> back::Layers {
    back::Layers {
        sheet: state.sheet_open(),
        measuring: state.measure.active(),
        selection: state.screen == Screen::Viewer && !app.session.selection().is_empty(),
        viewing: state.screen == Screen::Viewer && !app.session.docs.is_empty(),
    }
}

/// One Back press. Returns `true` when nothing is left to close and the app should exit.
pub fn back(app: &mut CadApp, state: &mut UiState, now: f64) -> bool {
    match back::decide(back_layers(app, state)) {
        Back::CloseSheet => state.close_sheet(now),
        Back::EndMeasure => end_measure(state),
        Back::ClearSelection => select::clear(app),
        Back::CloseDrawing => close_drawing(app, state),
        Back::Exit => return true,
    }
    false
}

/// The canvas rectangle, when a drawing is showing.
pub fn canvas_rect(app: &CadApp) -> Option<Rect> {
    let rect = app.canvas.rect?;
    xf(app, rect).map(|_| rect)
}

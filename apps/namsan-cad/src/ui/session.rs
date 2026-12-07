//! Keeping the open drawing across a process the system ended (see `resume.rs`).

use std::path::Path;

use cadcraft_engine::View;
use cadcraft_ui_egui::CadApp;

use super::{Screen, UiState};
use crate::resume::{self, Note};

/// The note is rewritten at most this often (seconds) while the view changes.
const WRITE_EVERY: f64 = 1.0;

/// What `UiState` remembers for the resume note.
#[derive(Default)]
pub struct Resume {
    /// The recent id of the drawing showing.
    pub current: Option<String>,
    /// A restored drawing's view, applied when its read finishes.
    pub pending: Option<Note>,
    last: Option<Note>,
    last_write: f64,
}

/// At start: when the system is restoring a previous instance and left a note, open that
/// drawing again; otherwise forget any note.
pub fn begin(state: &mut UiState, root: &Path, restored: bool, ctx: &egui::Context) {
    let note = resume::load(root).filter(|n| restored && state.library.recents.get(&n.id).is_some());
    match note {
        Some(note) => {
            log::info!("restoring the drawing from before the process ended: {}", note.id);
            state.library.open_recent(&note.id, ctx);
            state.resume.last = Some(note.clone());
            state.resume.pending = Some(note);
        }
        None => resume::clear(root),
    }
}

/// A drawing finished opening as the recent entry `id`: remember it, and put back the saved view
/// when this is the restored one.
pub fn opened(app: &mut CadApp, state: &mut UiState, id: &str) {
    state.resume.current = Some(id.to_owned());
    let Some(note) = state.resume.pending.take().filter(|n| n.id == id) else { return };
    if let (Some(view), Ok(st)) = (note.view, app.session.state_mut()) {
        st.set_view_quiet(view);
        app.canvas.zoom_pending = false;
        state.view_moved = true;
    }
}

/// Each frame: write the note while a drawing shows, remove it when none does.
pub fn sync(app: &CadApp, state: &mut UiState, root: &Path, ctx: &egui::Context) {
    let now = ctx.input(|i| i.time);
    let showing = state.screen == Screen::Viewer && !app.session.docs.is_empty();
    // A restored drawing is still being read: keep its note.
    if !showing && (state.library.busy() || state.resume.pending.is_some()) {
        return;
    }
    let want = showing.then(|| state.resume.current.clone()).flatten().map(|id| Note { id, view: state.view_moved.then(|| current_view(app)).flatten() });
    if want == state.resume.last {
        return;
    }
    match want {
        None => {
            resume::clear(root);
            state.resume.last = None;
        }
        Some(note) if now - state.resume.last_write >= WRITE_EVERY => {
            resume::save(root, &note);
            state.resume.last = Some(note);
            state.resume.last_write = now;
        }
        // Too soon after the last write: come back for it (an idle screen draws no frames).
        Some(_) => ctx.request_repaint_after(std::time::Duration::from_secs_f64(WRITE_EVERY)),
    }
}

fn current_view(app: &CadApp) -> Option<View> {
    app.session.state().ok().map(|st| st.view())
}

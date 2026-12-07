//! Opening drawings from the UI's point of view: take the files that arrived, finish the
//! background reads into the session, switch to the viewer, and report failures and partial
//! reads. The reading itself is in `library.rs`.

use cadcraft_ui_egui::CadApp;
use egui::{Align2, FontId, Order, Ui, vec2};
use serde_json::Value;

use super::sheet::Sheet;
use super::tokens::{self, Palette};
use super::widgets::{ButtonStyle, text_button};
use super::{Frame, Screen, UiState};
use crate::library::{Finished, THUMB_MAX_ENTITIES};
use crate::open_error;
use crate::strings::{Key, text};

/// Longest engine message kept for the details line.
const DETAIL_CHARS: usize = 160;

/// Run once a frame, before the screens draw.
pub fn pump(app: &mut CadApp, ui: &Ui, state: &mut UiState) {
    let ctx = ui.ctx().clone();
    if std::mem::take(&mut state.inbox_check) {
        for (name, raw) in state.library.take_inbox(&ctx) {
            fail(state, &name, 1, &raw);
        }
    }
    let late = state.library.expire(crate::library::OPEN_TIMEOUT);
    for f in state.library.poll().into_iter().chain(late) {
        finish(app, state, f, &ctx);
    }
    if state.library.poll_thumbs() {
        state.thumbs.clear();
    }
}

fn fail(state: &mut UiState, name: &str, size: u64, raw: &str) {
    log::warn!("open failed: {name}: {raw}");
    let problem = open_error::classify(name, size, raw);
    state.open_sheet(Sheet::OpenError { name: name.to_owned(), problem, detail: open_error::detail(raw, DETAIL_CHARS) });
}

fn finish(app: &mut CadApp, state: &mut UiState, f: Finished, ctx: &egui::Context) {
    let Finished { entry, fresh, result } = f;
    let opened = result.and_then(|file| {
        let before = app.session.docs.len();
        app.session.finish_open(file).map(|v| (before, v)).map_err(|e| e.to_string())
    });
    let (before, v) = match opened {
        Ok(ok) => ok,
        Err(raw) => {
            state.library.failed(&entry, fresh);
            return fail(state, &entry.name, entry.size, &raw);
        }
    };
    // One drawing at a time: a drawing opened while another is showing replaces it.
    for index in (0..before).rev() {
        if let Err(e) = app.run("close", serde_json::json!({ "index": index })) {
            log::warn!("closing the previous drawing failed: {e}");
        }
    }
    // A viewer always fits the drawing on open (a restored drawing gets its saved view back below): a saved view from the authoring tool is often a
    // small detail window, which looks like a broken file on a phone.
    app.canvas.zoom_pending = true;
    super::session::opened(app, state, &entry.id);
    state.partial_read = v.get("warnings").and_then(Value::as_array).is_some_and(|w| !w.is_empty());
    state.screen = Screen::Viewer;
    state.view_moved = false;
    state.sheet = None;
    state.toast = None;
    log::info!("opened {} ({} bytes, {} entities)", entry.name, entry.size, v.get("entities").and_then(Value::as_u64).unwrap_or(0));
    let thumb = app.session.state().ok().filter(|st| st.doc.entity_count() <= THUMB_MAX_ENTITIES).map(|st| st.drawing().clone());
    state.library.opened(entry.clone());
    if let Some(drawing) = thumb {
        state.library.make_thumb(&entry, drawing, ctx);
    }
}

/// The "Opening <name>… N s" card while a drawing is being read, with a cancel button.
pub fn progress(ui: &Ui, state: &mut UiState, frame: Frame) {
    let Some((name, secs)) = state.library.progress().map(|(n, s)| (n.to_owned(), s)) else {
        state.progress_rect = None;
        return;
    };
    let p = Palette::get();
    let ctx = ui.ctx();
    ctx.request_repaint_after(std::time::Duration::from_millis(100));
    let mut cancel = false;
    let card = egui::Area::new(ui.scope_id().with("ns_progress")).order(Order::Foreground).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| {
        egui::Frame::NONE
            .fill(p.screen)
            .stroke(egui::Stroke::new(1.0, p.accent))
            .corner_radius(tokens::RADIUS)
            .inner_margin(egui::Margin::symmetric(20, 16))
            .show(ui, |ui| {
                ui.set_width((ctx.content_rect().width() - 64.0).min(320.0));
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().color(p.accent));
                    ui.add(egui::Label::new(egui::RichText::new(format!("{}  {secs:.0} s", text(frame.lang, Key::Opening))).font(FontId::proportional(tokens::BODY)).color(p.text)));
                });
                ui.add(egui::Label::new(egui::RichText::new(&name).font(FontId::proportional(13.0)).color(p.text_dim)).truncate());
                ui.add_space(10.0);
                cancel = text_button(ui, text(frame.lang, Key::CancelOpen), ButtonStyle::Plain, "open_cancel");
            });
    });
    state.progress_rect = Some(card.response.rect);
    if cancel {
        state.library.cancel();
        state.progress_rect = None;
    }
}

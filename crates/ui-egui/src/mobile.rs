//! LOCAL(namsan): the frame bridge for the Namsan CAD mobile shell (`apps/namsan-cad`).
//!
//! [`CadApp::ui`] lays out the whole desktop window; the phone app wants the same per-frame
//! preparation (fonts, theme, input, pass geometry, language) with its own screen layout. Those
//! steps are private to this crate, so this module is the one place that calls them. It holds no
//! logic of its own: layout and behaviour live in the app crate.
//!
//! Dialogs: the engine's framework dialogs (open progress, file errors, notices) are still drawn
//! after `body`, so a failed open is visible. The desktop-only close/save prompts are not drawn:
//! the viewer never edits, so nothing is ever unsaved.

use crate::{CadApp, capture, control, dialogs, i18n, now_ms};

/// Run one UI pass of the mobile shell. `body` draws the screens inside `ui`.
pub fn viewer_ui(app: &mut CadApp, ui: &mut egui::Ui, body: impl FnOnce(&mut CadApp, &mut egui::Ui)) {
    let ctx = ui.ctx().clone();
    let first_pass = ctx.current_pass_index() == 0;
    if first_pass {
        app.ui_frame_begin(ui);
    } else {
        // Same rule as `CadApp::ui`: a second pass renders the first pass's state, never pans twice.
        ctx.input_mut(|input| {
            input.smooth_scroll_delta = egui::Vec2::ZERO;
            input.raw.events.retain(|event| !matches!(event, egui::Event::MouseWheel { .. } | egui::Event::Zoom(_)));
        });
    }
    capture::note_pass_geometry(app, &ctx);
    i18n::with_language(app.language(), || {
        let t0 = now_ms();
        app.sync_bars();
        control::begin_frame(&ctx);
        body(app, ui);
        app.opening.show(&ctx);
        dialogs::show(app, &ctx);
        app.run_framework_dialogs(ui);
        app.frame_ms = now_ms() - t0;
    });
    if first_pass {
        app.synthetic_injected = false;
    }
    if !craft_ui::runtime::frame::will_rerun(&ctx) {
        app.ui_frames = app.ui_frames.saturating_add(1);
        capture::issue(app, &ctx);
    }
}

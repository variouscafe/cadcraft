//! The mobile screens. Platform independent (egui + the engine only), so it builds and lints on
//! the desktop; the Android shell in `shell.rs` feeds it the insets and language.

pub mod start;
pub mod tokens;
pub mod viewer;
pub mod widgets;

use cadcraft_ui_egui::CadApp;
use egui::{FontId, Rect, Ui, pos2, vec2};

use crate::insets::Insets;
use crate::strings::{Key, Lang, text};
use tokens::Palette;

/// Which screen is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Start,
    Viewer,
}

/// Mobile UI state that is not the engine's.
pub struct UiState {
    pub screen: Screen,
    toast: Option<(Key, f64)>,
    /// The canvas was wider than tall in the last frame (`None` before the first one).
    landscape: Option<bool>,
    /// The canvas height in the last frame, to keep the on-screen scale across a rotation.
    canvas_height: Option<f32>,
    /// The user panned or zoomed since the drawing was last fitted (set by the touch layer,
    /// cleared by Fit and by closing the drawing); a rotation then keeps the view.
    pub view_moved: bool,
}

/// How long a toast stays, in seconds.
const TOAST_SECS: f64 = 2.0;

impl UiState {
    pub fn new() -> Self {
        Self { screen: Screen::Start, toast: None, landscape: None, canvas_height: None, view_moved: false }
    }

    /// Show a short message at the bottom of the screen.
    pub fn toast(&mut self, key: Key, now: f64) {
        self.toast = Some((key, now));
    }
}

impl Default for UiState {
    fn default() -> Self {
        Self::new()
    }
}

/// What a frame needs besides the app: insets in points and the language.
#[derive(Clone, Copy)]
pub struct Frame {
    pub insets: Insets,
    pub lang: Lang,
}

/// Draw the current screen and the toast.
pub fn show(app: &mut CadApp, ui: &mut Ui, state: &mut UiState, frame: Frame) {
    match state.screen {
        Screen::Start => start::show(app, ui, state, frame),
        Screen::Viewer => viewer::show(app, ui, state, frame),
    }
    draw_toast(ui, state, frame);
}

fn draw_toast(ui: &Ui, state: &mut UiState, frame: Frame) {
    let Some((key, since)) = state.toast else { return };
    let now = ui.input(|i| i.time);
    let age = now - since;
    if !(0.0..TOAST_SECS).contains(&age) {
        state.toast = None;
        return;
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    let p = Palette::get();
    let screen = ui.ctx().content_rect();
    let message = text(frame.lang, key);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("ns_toast")));
    let galley = painter.layout_no_wrap(message.to_owned(), FontId::proportional(tokens::BODY), p.on_toast);
    let size = galley.size() + vec2(32.0, 24.0);
    let bottom = screen.bottom() - frame.insets.bottom - tokens::TOOLBAR - 24.0;
    let rect = Rect::from_center_size(pos2(screen.center().x, bottom - size.y * 0.5), size);
    painter.rect_filled(rect, tokens::RADIUS, p.toast);
    painter.galley(rect.center() - galley.size() * 0.5, galley, p.on_toast);
}

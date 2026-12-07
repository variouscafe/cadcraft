//! The mobile screens. Platform independent (egui + the engine only), so it builds and lints on
//! the desktop; the Android shell in `shell.rs` feeds it the insets and language.

pub mod actions;
pub mod banner;
pub mod info;
pub mod layers;
pub mod layouts;
pub mod license;
pub mod measure_bar;
pub mod more;
pub mod open;
pub mod session;
pub mod sheet;
pub mod start;
pub mod thumbs;
pub mod tokens;
pub mod viewer;
pub mod widgets;

use cadcraft_ui_egui::CadApp;
use egui::{FontId, Rect, Ui, pos2, vec2};

use crate::insets::Insets;
use crate::library::Library;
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
    pub(crate) toast: Option<(Key, f64)>,
    /// The canvas was wider than tall in the last frame (`None` before the first one).
    landscape: Option<bool>,
    /// The canvas height in the last frame, to keep the on-screen scale across a rotation.
    canvas_height: Option<f32>,
    /// The user panned or zoomed since the drawing was last fitted (set by the touch layer,
    /// cleared by Fit and by closing the drawing); a rotation then keeps the view.
    pub view_moved: bool,
    pub library: Library,
    pub thumbs: thumbs::Thumbs,
    /// The sheet showing over the screen, if any.
    pub sheet: Option<sheet::Sheet>,
    pub sheet_view: sheet::SheetView,
    /// Where the sheet is (last frame), so the canvas leaves its touches alone.
    pub sheet_rect: Option<Rect>,
    /// Width the landscape side panel takes at the right (the toolbar leaves it free); 0 when
    /// there is none.
    pub side_reserved: f32,
    pub measure: crate::measure::Measure,
    /// Where the measure card is (last frame).
    pub measure_rect: Option<Rect>,
    /// Where the "opening" card is (last frame).
    pub progress_rect: Option<Rect>,
    /// What the resume note tracks (see `session.rs`).
    pub resume: session::Resume,
    /// The finger on the canvas, for the measure snap preview.
    pub finger: Option<egui::Pos2>,
    /// The state before the last tap, to undo it when the tap turns out to be half of a double
    /// tap (which zooms): the time of that tap and the state.
    pub tap_undo: Option<(f64, actions::TapUndo)>,
    /// Text to put on the clipboard (the shell hands it to the system).
    pub copy_request: Option<String>,
    /// The drawing just opened was read with parts left out: show the banner.
    pub partial_read: bool,
    /// The user asked for the system file picker (the shell takes this and shows it).
    pub pick_requested: bool,
    /// Files may be waiting in the inbox (the shell sets this when Java reports one).
    pub inbox_check: bool,
    pub settings: crate::settings::Settings,
    settings_path: std::path::PathBuf,
    /// The settings changed since the shell last applied them (to the system and the engine).
    pub settings_changed: bool,
    /// Share files being made.
    pub exports: crate::export::Exports,
    /// A share file is ready: the shell opens the share sheet for it.
    pub share_request: Option<crate::export::Ready>,
}

/// How long a toast stays, in seconds.
const TOAST_SECS: f64 = 2.0;

impl UiState {
    /// `root` is the app-private folder holding the inbox and the recent copies.
    pub fn new(root: std::path::PathBuf) -> Self {
        let settings_path = root.join("settings.json");
        let exports = crate::export::Exports::new(&root);
        // A report left by a crash: shown once, then forgotten.
        let last_problem = crate::crash::pending(&root);
        crate::crash::dismiss(&root);
        let mut me = Self {
            settings: crate::settings::Settings::load(&settings_path),
            settings_path,
            settings_changed: true,
            exports,
            share_request: None,
            screen: Screen::Start,
            toast: None,
            landscape: None,
            canvas_height: None,
            view_moved: false,
            library: Library::new(root),
            thumbs: thumbs::Thumbs::default(),
            sheet: None,
            sheet_view: sheet::SheetView::default(),
            sheet_rect: None,
            side_reserved: 0.0,
            measure: crate::measure::Measure::Off,
            measure_rect: None,
            progress_rect: None,
            resume: session::Resume::default(),
            finger: None,
            copy_request: None,
            tap_undo: None,
            partial_read: false,
            pick_requested: false,
            inbox_check: true,
        };
        if let Some(report) = last_problem {
            me.open_sheet(sheet::Sheet::LastProblem(report));
        }
        me
    }

    /// Change a setting, keep it, and tell the shell to apply it.
    pub fn change_settings(&mut self, change: impl FnOnce(&mut crate::settings::Settings)) {
        change(&mut self.settings);
        self.settings_changed = true;
        if let Err(e) = self.settings.save(&self.settings_path) {
            log::warn!("could not save the settings: {e}");
        }
    }

    /// Forget what a failed start recorded about the graphics path.
    pub fn reset_gpu_record(&self) {
        if let Some(root) = self.settings_path.parent() {
            crate::gpu::clear(root);
        }
    }

    /// Show a short message at the bottom of the screen.
    pub fn toast(&mut self, key: Key, now: f64) {
        self.toast = Some((key, now));
    }
}

/// What a frame needs besides the app: insets in points, the language and whether a drawing is
/// being viewed (the session always holds an empty untitled document, so its document list is
/// no sign of one).
#[derive(Clone, Copy)]
pub struct Frame {
    pub insets: Insets,
    pub lang: Lang,
    pub viewing: bool,
}

/// Draw the current screen and the toast.
pub fn show(app: &mut CadApp, ui: &mut Ui, state: &mut UiState, frame: Frame) {
    open::pump(app, ui, state);
    match state.screen {
        Screen::Start => start::show(app, ui, state, frame),
        Screen::Viewer => viewer::show(app, ui, state, frame),
    }
    if state.screen == Screen::Viewer {
        banner::show(ui, state, frame);
    }
    if state.screen == Screen::Viewer {
        measure_card(app, ui, state, frame);
    }
    more::poll_share(state, ui.input(|i| i.time));
    sheet::show(app, ui, state, frame);
    open::progress(ui, state, frame);
    more::progress(ui, state, frame);
    draw_toast(ui, state, frame);
}

/// The measure card, and what its buttons ask for.
fn measure_card(app: &mut CadApp, ui: &mut Ui, state: &mut UiState, frame: Frame) {
    match measure_bar::card(app, ui, state, frame) {
        measure_bar::Action::None => {}
        measure_bar::Action::End => actions::end_measure(state),
        measure_bar::Action::Again => state.measure = crate::measure::Measure::First,
        measure_bar::Action::Copy(s) => {
            state.copy_request = Some(s);
            state.toast(Key::Copied, ui.input(|i| i.time));
        }
    }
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
    // Above the toolbar, or above the measure card when that is showing.
    let bottom = state.measure_rect.map_or(screen.bottom() - frame.insets.bottom - tokens::TOOLBAR - 24.0, |r| r.top() - 12.0);
    let rect = Rect::from_center_size(pos2(screen.center().x, bottom - size.y * 0.5), size);
    painter.rect_filled(rect, tokens::RADIUS, p.toast);
    painter.galley(rect.center() - galley.size() * 0.5, galley, p.on_toast);
}

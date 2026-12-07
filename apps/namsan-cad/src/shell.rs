//! The eframe app: owns the [`CadApp`] and the mobile UI state, and feeds the screens the insets
//! and language each frame.

use cadcraft_engine::Session;
use cadcraft_ui_egui::theme::ThemePref;
use cadcraft_ui_egui::{CadApp, Services, mobile};

use crate::insets::Insets;
use crate::platform;
use crate::strings::Lang;
use crate::touch::TouchLayer;
use crate::ui::{self, UiState};

pub struct Shell {
    app: CadApp,
    state: UiState,
    touch: TouchLayer,
}

impl Shell {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cadcraft_ui_egui::framework::install_headless(&cc.egui_ctx);
        let services = Services { no_file_system: true, ..Services::default() };
        let mut app = CadApp::new(Session::new(), services);
        if let Some(rs) = &cc.wgpu_render_state {
            app.set_wgpu(rs, None);
        } else {
            log::warn!("no wgpu render state: the canvas draws with egui shapes");
        }
        // A viewer: no command line, ViewCube, viewport label, grid or dynamic input on the canvas.
        app.ui.show_command_line = false;
        app.ui.show_viewcube = false;
        app.canvas.hide_viewport_label = true;
        app.session.settings.gridmode = false;
        app.session.settings.dynmode = false;
        platform::set_wake(cc.egui_ctx.clone());
        Self { app, state: UiState::new(platform::data_dir()), touch: TouchLayer::default() }
    }

    /// Follow the system appearance (the Java side reports it).
    fn sync_theme(&mut self) {
        // The system appearance until M5 adds the explicit setting (ThemePref::System would
        // need winit to report the theme, which NativeActivity does not).
        self.app.ui.theme = if platform::system_is_dark() { ThemePref::Dark } else { ThemePref::Light };
    }

    /// Follow the system language (the Java side reports it; an explicit setting comes in M5).
    fn sync_language(&mut self) {
        let want = if platform::system_is_korean() { "ko" } else { "en" };
        if self.app.system_languages.first().map(String::as_str) != Some(want) {
            self.app.system_languages = vec![want.to_owned()];
        }
    }
}

impl eframe::App for Shell {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.sync_language();
        self.sync_theme();
        self.app.logic(ctx);
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.app.raw_input_hook(ctx, raw);
        self.app.before_input(ctx);
        let viewing = self.state.screen == ui::Screen::Viewer && !self.app.session.docs.is_empty() && self.state.sheet.is_none();
        let insets = Insets::current_px().to_points(ctx.pixels_per_point());
        self.touch.blocked = self.state.partial_read.then(|| ui::banner::rect(ctx.content_rect(), insets));
        self.touch.process(&mut self.app, ctx, raw, viewing);
        self.state.view_moved |= self.touch.take_moved();
        // Taps and long presses are for the selection of M4; for now they only reach the log.
        for at in self.touch.taps.drain(..) {
            log::debug!("tap at {at:?}");
        }
        for at in self.touch.long_presses.drain(..) {
            log::debug!("long press at {at:?}");
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let insets = Insets::current_px().to_points(ui.ctx().pixels_per_point());
        let frame = ui::Frame { insets, lang: Lang::from_code(self.app.language()) };
        let Self { app, state, touch } = self;
        state.inbox_check |= platform::take_inbox_dirty();
        if std::mem::take(&mut state.pick_requested) {
            platform::pick_file();
        }
        let was_moved = state.view_moved;
        mobile::viewer_ui(app, ui, |app, ui| ui::show(app, ui, state, frame));
        if was_moved && !state.view_moved {
            // Fit or close: a glide or zoom still running must not undo it.
            touch.reset();
        }
    }
}

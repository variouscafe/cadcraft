//! The eframe app: owns the [`CadApp`] and the mobile UI state, and feeds the screens the insets
//! and language each frame.

use cadcraft_engine::Session;
use cadcraft_ui_egui::theme::ThemePref;
use cadcraft_ui_egui::{CadApp, Services, mobile};

use crate::gpu::{self, Plan, Record};
use crate::insets::Insets;
use crate::platform;
use crate::strings::{Key, Lang, text};
use crate::touch::TouchLayer;
use crate::ui::{self, UiState};

pub struct Shell {
    /// The graphics path this run started with and the app folder, until a few frames have been
    /// shown and the path is recorded as working.
    gpu_pending: Option<(Plan, std::path::PathBuf, u32)>,
    /// The app-private folder.
    root: std::path::PathBuf,
    app: CadApp,
    state: UiState,
    touch: TouchLayer,
    last_back: Option<std::time::Instant>,
}

/// Frames drawn before a graphics path counts as working.
const GPU_CONFIRM_FRAMES: u32 = 5;
/// Back presses closer together than this count once.
const BACK_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(120);

impl Shell {
    pub fn new(cc: &eframe::CreationContext<'_>, plan: Plan, root: std::path::PathBuf) -> Self {
        cadcraft_ui_egui::framework::install_headless(&cc.egui_ctx);
        let services = Services { no_file_system: true, ..Services::default() };
        let mut app = CadApp::new(Session::new(), services);
        if let Some(rs) = &cc.wgpu_render_state {
            let info = rs.adapter.get_info();
            log::info!("graphics: {:?} {} ({:?})", info.backend, info.name, info.device_type);
            app.set_wgpu(rs, None);
        } else {
            log::warn!("no wgpu render state: the canvas draws with egui shapes");
        }
        // A viewer: no command line, ViewCube, viewport label, grid or dynamic input on the canvas.
        app.ui.show_command_line = false;
        app.ui.show_viewcube = false;
        app.canvas.hide_viewport_label = true;
        app.canvas.hide_origin_axes = true;
        app.session.settings.gridmode = false;
        app.session.settings.dynmode = false;
        // Selected objects are highlighted but show no editing grips (there is no editing).
        app.session.settings.grips = 0;
        platform::set_wake(cc.egui_ctx.clone());
        let mut state = UiState::new(platform::data_dir());
        ui::session::begin(&mut state, &root, platform::restored(), &cc.egui_ctx);
        Self { gpu_pending: Some((plan, root.clone(), 0)), root, app, state, touch: TouchLayer::default(), last_back: None }
    }

    /// The chosen appearance, or the system's (the Java side reports it; `ThemePref::System`
    /// would need winit to report the theme, which NativeActivity does not).
    fn sync_theme(&mut self) {
        let dark = self.state.settings.dark(platform::system_is_dark());
        self.app.ui.theme = if dark { ThemePref::Dark } else { ThemePref::Light };
    }

    /// The chosen language, or the system's (the Java side reports it).
    fn sync_language(&mut self) {
        let want = self.state.settings.language_code(platform::system_is_korean());
        if self.app.system_languages.first().map(String::as_str) != Some(want) {
            self.app.system_languages = vec![want.to_owned()];
        }
    }
}

impl Shell {
    /// Pass a changed setting on: lineweights to the engine, theme mode and rotation lock to the
    /// activity (the status-bar icons must match the app's theme, not only the system's).
    fn apply_settings(&mut self) {
        let s = self.state.settings;
        self.app.session.settings.lwdisplay = s.lineweights;
        if std::mem::take(&mut self.state.settings_changed) {
            platform::set_theme_mode(s.theme.java_mode());
            platform::set_rotation_lock(s.rotation_lock);
        }
    }
}

impl eframe::App for Shell {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);
        // One physical press can be reported by both routes (key event and predictive-back
        // callback) on some systems: presses closer than this are one.
        let presses = platform::take_backs();
        if presses > 0 && self.last_back.is_none_or(|t| t.elapsed() > BACK_DEBOUNCE) {
            self.last_back = Some(std::time::Instant::now());
            if ui::actions::back(&mut self.app, &mut self.state, now) {
                platform::exit_app();
            }
            ctx.request_repaint();
        }
        self.sync_language();
        self.sync_theme();
        self.apply_settings();
        self.app.logic(ctx);
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        // Before API 33 the Back key arrives as a key event (winit consumes it, so the activity's
        // onBackPressed never runs); from API 33 on it comes through `nativeBack`.
        raw.events.retain(|e| match e {
            egui::Event::Key { key: egui::Key::BrowserBack, pressed, repeat: false, .. } => {
                log::info!("back key event reached egui (pressed={pressed})");
                if !pressed {
                    platform::note_back();
                }
                false
            }
            _ => true,
        });
        self.app.raw_input_hook(ctx, raw);
        self.app.before_input(ctx);
        let viewing = self.state.screen == ui::Screen::Viewer && !self.app.session.docs.is_empty() && !self.state.modal_open();
        let insets = Insets::current_px().to_points(ctx.pixels_per_point());
        // The banner, the sheet and the measure card sit over the canvas: their touches are the UI's.
        let banner = self.state.partial_read.then(|| ui::banner::rect(ctx.content_rect(), insets));
        self.touch.blocked = banner.into_iter().chain(self.state.sheet_rect).chain(self.state.measure_rect).chain(self.state.progress_rect).collect();
        self.touch.process(&mut self.app, ctx, raw, viewing);
        self.state.view_moved |= self.touch.take_moved();
        self.state.finger = self.touch.finger;
        let now = raw.time.unwrap_or(0.0);
        let taps = std::mem::take(&mut self.touch.taps);
        let doubles = std::mem::take(&mut self.touch.double_taps).len();
        if let Some(rect) = ui::actions::canvas_rect(&self.app).filter(|_| viewing) {
            ui::actions::taps(&mut self.app, &mut self.state, rect, &taps, doubles, now);
        }
        for at in self.touch.long_presses.drain(..) {
            log::debug!("long press at {at:?}");
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let insets = Insets::current_px().to_points(ui.ctx().pixels_per_point());
        let open_drawing = self.state.screen == ui::Screen::Viewer && !self.app.session.docs.is_empty();
        let frame = ui::Frame { insets, lang: Lang::from_code(self.app.language()), viewing: open_drawing };
        let Self { app, state, touch, .. } = self;
        state.inbox_check |= platform::take_inbox_dirty();
        if std::mem::take(&mut state.pick_requested) {
            platform::pick_file();
        }
        if let Some(t) = state.copy_request.take() {
            platform::copy_text(&t);
        }
        if let Some(ready) = state.share_request.take() {
            let lang = Lang::from_code(app.language());
            let title = text(lang, if ready.kind == crate::export::Kind::Png { Key::ShareTitleImage } else { Key::ShareTitlePdf });
            platform::share_file(&ready.path, ready.kind.mime(), title);
        }
        // A few frames shown: this graphics path works, so the next start keeps it.
        if let Some((plan, root, frames)) = &mut self.gpu_pending {
            *frames += 1;
            if *frames >= GPU_CONFIRM_FRAMES {
                gpu::save(root, Record { plan: *plan, worked: true });
                self.gpu_pending = None;
            }
        }
        let was_moved = state.view_moved;
        mobile::viewer_ui(app, ui, |app, ui| ui::show(app, ui, state, frame));
        ui::session::sync(app, state, &self.root, ui.ctx());
        if was_moved && !state.view_moved {
            // Fit or close: a glide or zoom still running must not undo it.
            touch.reset();
        }
    }
}

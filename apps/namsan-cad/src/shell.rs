//! The eframe app: owns the [`CadApp`] and, for now, shows its full interface with the sample
//! drawing open. The phone-first viewer layout replaces the desktop chrome in the next step.

use cadcraft_engine::Session;
use cadcraft_ui_egui::{CadApp, Services};

pub struct Shell {
    app: CadApp,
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
        if let Err(e) = app.run("ui.sample", serde_json::json!({})) {
            log::warn!("sample drawing did not open: {e:?}");
        }
        Self { app }
    }
}

impl eframe::App for Shell {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.app.logic(ctx);
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.app.raw_input_hook(ctx, raw);
        self.app.before_input(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.app.ui(ui);
    }
}

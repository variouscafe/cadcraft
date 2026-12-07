//! The "More" menu and the pages behind it: drawing information, settings, about. Each `body`
//! draws below the sheet's title and says what the user chose.

use cadcraft_ui_egui::CadApp;
use cadcraft_ui_egui::icons::Icon;
use egui::{Align2, FontId, Order, RichText, ScrollArea, Ui, vec2};

use super::sheet::Sheet;
use super::tokens::{self, Palette};
use super::widgets::{ButtonStyle, menu_row, segmented, switch_row, text_button};
use super::{Frame, UiState, license};
use crate::export::{self, Kind};
use crate::settings::{LangChoice, Settings, ThemeChoice};
use crate::strings::{Key, Lang, text};

/// What the user chose on one of these pages.
pub enum Out {
    Share(Kind),
    DrawingInfo,
    Settings,
    About,
    Licenses,
    Theme(ThemeChoice),
    Language(LangChoice),
    Lineweights(bool),
    RotationLock(bool),
    GlCompat(bool),
}

/// The menu. The share and drawing-information entries need an open drawing.
pub fn menu(ui: &mut Ui, lang: Lang, drawing: bool) -> Option<Out> {
    let t = |k: Key| text(lang, k);
    let mut out = None;
    if drawing {
        if menu_row(ui, Icon::Share, t(Key::ShareImage), false, "more_png") {
            out = Some(Out::Share(Kind::Png));
        }
        if menu_row(ui, Icon::Export, t(Key::SharePdf), false, "more_pdf") {
            out = Some(Out::Share(Kind::Pdf));
        }
        if menu_row(ui, Icon::Properties, t(Key::DrawingInfo), false, "more_info") {
            out = Some(Out::DrawingInfo);
        }
    }
    if menu_row(ui, Icon::Gear, t(Key::Settings), false, "more_settings") {
        out = Some(Out::Settings);
    }
    if menu_row(ui, Icon::Help, t(Key::About), false, "more_about") {
        out = Some(Out::About);
    }
    out
}

/// The settings page.
pub fn settings(ui: &mut Ui, s: &Settings, lang: Lang, height: f32) -> Option<Out> {
    let p = Palette::get();
    let t = |k: Key| text(lang, k);
    let mut out = None;
    let heading = |ui: &mut Ui, k: Key| {
        ui.add_space(10.0);
        ui.label(RichText::new(t(k)).font(FontId::proportional(14.0)).color(p.text_dim));
        ui.add_space(6.0);
    };
    ScrollArea::vertical().max_height((height - 60.0).max(120.0)).auto_shrink([false, false]).show(ui, |ui| {
        heading(ui, Key::SetTheme);
        let themes = [(ThemeChoice::System, t(Key::ThemeSystem)), (ThemeChoice::Light, t(Key::ThemeLight)), (ThemeChoice::Dark, t(Key::ThemeDark))];
        if let Some(v) = segmented(ui, "set_theme", &themes, s.theme) {
            out = Some(Out::Theme(v));
        }
        heading(ui, Key::SetLanguage);
        let langs = [(LangChoice::System, t(Key::LangSystem)), (LangChoice::Ko, t(Key::LangKo)), (LangChoice::En, t(Key::LangEn))];
        if let Some(v) = segmented(ui, "set_lang", &langs, s.language) {
            out = Some(Out::Language(v));
        }
        ui.add_space(14.0);
        if let Some(v) = switch_row(ui, t(Key::SetLineweights), t(Key::SetLineweightsHint), s.lineweights, "set_lw") {
            out = Some(Out::Lineweights(v));
        }
        if let Some(v) = switch_row(ui, t(Key::SetRotation), t(Key::SetRotationHint), s.rotation_lock, "set_rot") {
            out = Some(Out::RotationLock(v));
        }
        // Hidden: shown once the About page's version line was tapped seven times, or when on.
        if (s.gl_compat || advanced_unlocked(ui))
            && let Some(v) = switch_row(ui, t(Key::SetGlCompat), t(Key::SetGlCompatHint), s.gl_compat, "set_gl")
        {
            out = Some(Out::GlCompat(v));
        }
        ui.add_space(8.0);
        if menu_row(ui, Icon::List, t(Key::SetLicenses), true, "set_licenses") {
            out = Some(Out::Licenses);
        }
        if menu_row(ui, Icon::Help, t(Key::About), true, "set_about") {
            out = Some(Out::About);
        }
        ui.add_space(tokens::GUTTER);
    });
    out
}

/// Taps of the About page's version line that unlock the hidden options.
const UNLOCK_TAPS: u8 = 7;

fn taps_id() -> egui::Id {
    egui::Id::NULL.with("ns_advanced_taps")
}

fn count_version_tap(ui: &Ui) {
    ui.data_mut(|d| {
        let n: &mut u8 = d.get_temp_mut_or_default(taps_id());
        *n = n.saturating_add(1);
    });
}

/// Whether the version line was tapped enough (this run) to show the hidden options.
fn advanced_unlocked(ui: &Ui) -> bool {
    ui.data(|d| d.get_temp::<u8>(taps_id())).unwrap_or(0) >= UNLOCK_TAPS
}

/// The about page.
pub fn about(ui: &mut Ui, lang: Lang, height: f32) -> Option<Out> {
    let p = Palette::get();
    let t = |k: Key| text(lang, k);
    let mut out = None;
    ScrollArea::vertical().max_height((height - 60.0).max(120.0)).auto_shrink([false, false]).show(ui, |ui| {
        ui.add_space(8.0);
        ui.label(RichText::new(t(Key::AppName)).font(FontId::proportional(28.0)).color(p.text).strong());
        ui.add_space(2.0);
        let version = ui.add(egui::Label::new(RichText::new(format!("{} {}", t(Key::AboutVersion), crate::format::APP_VERSION)).font(FontId::proportional(14.0)).color(p.text_dim)).sense(egui::Sense::click()));
        if version.clicked() {
            count_version_tap(ui);
        }
        ui.add_space(16.0);
        ui.add(egui::Label::new(RichText::new(t(Key::AboutBody)).font(FontId::proportional(tokens::BODY)).color(p.text)).wrap());
        ui.add_space(12.0);
        ui.add(egui::Label::new(RichText::new(t(Key::AboutTrademark)).font(FontId::proportional(13.0)).color(p.text_dim)).wrap());
        ui.add_space(20.0);
        if text_button(ui, t(Key::SetLicenses), ButtonStyle::Plain, "about_licenses") {
            out = Some(Out::Licenses);
        }
        ui.add_space(tokens::GUTTER);
    });
    out
}

/// Do what `out` asks. `ctx` wakes the UI when a share file is ready.
pub fn apply(app: &CadApp, state: &mut UiState, out: Out, ctx: &egui::Context) {
    let now = ctx.input(|i| i.time);
    match out {
        Out::Share(kind) => {
            state.close_sheet(now);
            start_share(app, state, kind, ctx);
        }
        Out::DrawingInfo => state.open_sheet(Sheet::DrawingInfo),
        Out::Settings => state.open_sheet(Sheet::Settings),
        Out::About => state.open_sheet(Sheet::About),
        Out::Licenses => state.open_sheet(Sheet::Licenses(license::State::default())),
        Out::Theme(v) => state.change_settings(|s| s.theme = v),
        Out::Language(v) => state.change_settings(|s| s.language = v),
        Out::Lineweights(v) => state.change_settings(|s| s.lineweights = v),
        Out::RotationLock(v) => state.change_settings(|s| s.rotation_lock = v),
        Out::GlCompat(v) => {
            state.change_settings(|s| s.gl_compat = v);
            // The user's choice replaces whatever a past failure recorded.
            state.reset_gpu_record();
            state.toast(Key::RestartToApply, now);
        }
    }
}

/// Render the current view (PNG) or the whole drawing (PDF) on a worker thread; the finished
/// file is taken by `poll_share`.
fn start_share(app: &CadApp, state: &mut UiState, kind: Kind, ctx: &egui::Context) {
    let (Some(rect), Ok(st)) = (app.canvas.rect, app.session.state()) else { return };
    let ppp = ctx.pixels_per_point();
    let job = export::Job {
        kind,
        drawing: st.drawing().clone(),
        space: app.session.space(),
        window: export::view_window(st.view(), f64::from(rect.aspect_ratio())),
        size: export::image_size(rect.width() * ppp, rect.height() * ppp),
        title: app.session.docs.get(app.session.active).map(|d| d.title.clone()).unwrap_or_default(),
    };
    let wake = ctx.clone();
    state.exports.start(job, move || wake.request_repaint());
}

/// A finished export becomes a share request (the shell opens the system share sheet); a failed
/// one a toast. Runs once a frame.
pub fn poll_share(state: &mut UiState, now: f64) {
    match state.exports.poll() {
        Some(Ok(ready)) => state.share_request = Some(ready),
        Some(Err(e)) => {
            log::warn!("export failed: {e}");
            state.toast(Key::ShareFailed, now);
        }
        None => {}
    }
}

/// The "Preparing… N s" card while a share file is being made.
pub fn progress(ui: &Ui, state: &UiState, frame: Frame) {
    let Some((kind, secs)) = state.exports.busy() else { return };
    let p = Palette::get();
    let ctx = ui.ctx();
    ctx.request_repaint_after(std::time::Duration::from_millis(100));
    let name = text(frame.lang, if kind == Kind::Png { Key::ShareImage } else { Key::SharePdf });
    egui::Area::new(ui.scope_id().with("ns_export_progress")).order(Order::Foreground).anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).interactable(false).show(ctx, |ui| {
        egui::Frame::NONE.fill(p.screen).stroke(egui::Stroke::new(1.0, p.accent)).corner_radius(tokens::RADIUS).inner_margin(egui::Margin::symmetric(20, 16)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().color(p.accent));
                ui.add(egui::Label::new(RichText::new(format!("{}  {secs:.0} s", text(frame.lang, Key::Preparing))).font(FontId::proportional(tokens::BODY)).color(p.text)));
            });
            ui.add(egui::Label::new(RichText::new(name).font(FontId::proportional(13.0)).color(p.text_dim)));
        });
    });
}

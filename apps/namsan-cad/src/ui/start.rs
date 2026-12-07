//! The start screen: logo, open buttons and the recent-files list (empty until M3).

use cadcraft_ui_egui::CadApp;
use cadcraft_ui_egui::icons::Icon;
use egui::{Align, FontId, Layout, Margin, ScrollArea, Ui, vec2};

use super::tokens::{self, Palette};
use super::widgets::big_button;
use super::{Frame, Screen, UiState};
use crate::strings::{Key, text};

/// Content column cap, so the buttons stay thumb-sized on tablets and in landscape.
const MAX_WIDTH: f32 = 420.0;

pub fn show(app: &mut CadApp, ui: &mut Ui, state: &mut UiState, frame: Frame) {
    let p = Palette::get();
    let i = frame.insets;
    let margin = Margin {
        left: (i.left + tokens::GUTTER) as i8,
        right: (i.right + tokens::GUTTER) as i8,
        top: (i.top + tokens::GUTTER) as i8,
        bottom: (i.bottom + tokens::GUTTER) as i8,
    };
    egui::CentralPanel::default().frame(egui::Frame::NONE.fill(p.screen).inner_margin(margin)).show(ui, |ui| {
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let width = ui.available_width().min(MAX_WIDTH);
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.add_space(48.0);
                ui.label(egui::RichText::new(text(frame.lang, Key::AppName)).font(FontId::proportional(34.0)).color(p.text).strong());
                ui.add_space(6.0);
                ui.label(egui::RichText::new(text(frame.lang, Key::Tagline)).font(FontId::proportional(tokens::BODY)).color(p.text_dim));
                ui.add_space(40.0);
                ui.allocate_ui(vec2(width, 0.0), |ui| {
                    ui.set_width(width);
                    if big_button(ui, text(frame.lang, Key::OpenFile), Icon::Open, true, "open_file") {
                        state.toast(Key::ComingSoon, ui.input(|i| i.time));
                    }
                    ui.add_space(12.0);
                    if big_button(ui, text(frame.lang, Key::OpenSample), Icon::New, false, "open_sample") {
                        open_sample(app, state);
                    }
                    ui.add_space(32.0);
                    recent_section(ui, frame, width);
                });
            });
        });
    });
}

fn open_sample(app: &mut CadApp, state: &mut UiState) {
    if let Err(e) = app.run("ui.sample", serde_json::json!({})) {
        log::warn!("sample drawing did not open: {e}");
        return;
    }
    state.screen = Screen::Viewer;
}

fn recent_section(ui: &mut Ui, frame: Frame, width: f32) {
    let p = Palette::get();
    ui.with_layout(Layout::top_down(Align::Min), |ui| {
        ui.label(egui::RichText::new(text(frame.lang, Key::RecentFiles)).font(FontId::proportional(tokens::BODY)).color(p.text).strong());
        ui.add_space(8.0);
        let (rect, _) = ui.allocate_exact_size(vec2(width, 96.0), egui::Sense::hover());
        ui.painter().rect_stroke(rect, tokens::RADIUS, egui::Stroke::new(1.0, p.bar_border), egui::StrokeKind::Inside);
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text(frame.lang, Key::RecentEmpty), FontId::proportional(14.0), p.text_dim);
    });
}

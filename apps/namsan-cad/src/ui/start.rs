//! The start screen: logo, open buttons and the recent-files list.

use cadcraft_ui_egui::CadApp;
use cadcraft_ui_egui::icons::Icon;
use egui::{Align, FontId, Layout, Margin, Rect, ScrollArea, Ui, pos2, vec2};

use super::tokens::{self, Palette};
use super::sheet::Sheet;
use super::widgets::{big_button, icon_button};
use super::{Frame, Screen, UiState};
use crate::format;
use crate::recent::Entry;
use crate::strings::{Key, text};

/// Height of a recent-file row.
const ROW_HEIGHT: f32 = 72.0;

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
                        state.pick_requested = true;
                    }
                    ui.add_space(12.0);
                    if big_button(ui, text(frame.lang, Key::OpenSample), Icon::New, false, "open_sample") {
                        open_sample(app, state);
                    }
                    ui.add_space(32.0);
                    recent_section(ui, state, frame, width);
                });
            });
        });
        // The menu (settings, about) is reachable before any drawing is open.
        let screen = ui.ctx().content_rect();
        let button = Rect::from_min_size(pos2(screen.right() - i.right - 4.0 - tokens::MIN_TOUCH, screen.top() + i.top + 4.0), vec2(tokens::MIN_TOUCH, tokens::MIN_TOUCH));
        if icon_button(ui, button, Icon::Menu, text(frame.lang, Key::More), "start_more") {
            state.open_sheet(Sheet::More);
        }
    });
}

fn open_sample(app: &mut CadApp, state: &mut UiState) {
    if let Err(e) = app.run("ui.sample", serde_json::json!({})) {
        log::warn!("sample drawing did not open: {e}");
        return;
    }
    state.screen = Screen::Viewer;
}

fn recent_section(ui: &mut Ui, state: &mut UiState, frame: Frame, width: f32) {
    let p = Palette::get();
    let entries = state.library.recents.entries.clone();
    ui.with_layout(Layout::top_down(Align::Min), |ui| {
        ui.label(egui::RichText::new(text(frame.lang, Key::RecentFiles)).font(FontId::proportional(tokens::BODY)).color(p.text).strong());
        ui.add_space(8.0);
        if entries.is_empty() {
            let (rect, _) = ui.allocate_exact_size(vec2(width, 96.0), egui::Sense::hover());
            ui.painter().rect_stroke(rect, tokens::RADIUS, egui::Stroke::new(1.0, p.bar_border), egui::StrokeKind::Inside);
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text(frame.lang, Key::RecentEmpty), FontId::proportional(14.0), p.text_dim);
            return;
        }
        let now = crate::library::now_ms();
        for e in &entries {
            match recent_row(ui, state, frame, width, e, now) {
                RowAction::Open => state.library.open_recent(&e.id, ui.ctx()),
                RowAction::Menu => state.open_sheet(Sheet::RecentActions { id: e.id.clone(), name: e.name.clone() }),
                RowAction::None => {}
            }
            ui.add_space(8.0);
        }
        ui.add_space(4.0);
        ui.label(egui::RichText::new(text(frame.lang, Key::LongPressHint)).font(FontId::proportional(12.0)).color(p.text_dim));
    });
}

enum RowAction {
    None,
    Open,
    Menu,
}

/// One recent file: thumbnail, name, "size - when". Tap opens, a long press opens the menu.
fn recent_row(ui: &mut Ui, state: &mut UiState, frame: Frame, width: f32, e: &Entry, now: u64) -> RowAction {
    let p = Palette::get();
    let (rect, _) = ui.allocate_exact_size(vec2(width, ROW_HEIGHT), egui::Sense::hover());
    let resp = ui.interact(rect, ui.scope_id().with(("recent", &e.id)), egui::Sense::click());
    let fill = if resp.is_pointer_button_down_on() { p.card_hover } else { p.card };
    ui.painter().rect_filled(rect, tokens::RADIUS, fill);
    let thumb = Rect::from_min_size(pos2(rect.left() + 12.0, rect.center().y - 24.0), vec2(64.0, 48.0));
    match state.thumbs.get(ui.ctx(), &state.library.store, e) {
        Some(tex) => {
            egui::Image::from_texture(egui::load::SizedTexture::new(tex.id(), thumb.size())).corner_radius(6.0).paint_at(ui, thumb);
        }
        None => {
            ui.painter().rect_filled(thumb, 6.0, p.bar);
            let ext = e.name.rsplit_once('.').map(|(_, x)| x.to_ascii_uppercase()).unwrap_or_default();
            ui.painter().text(thumb.center(), egui::Align2::CENTER_CENTER, ext, FontId::proportional(13.0), p.text_dim);
        }
    }
    let left = thumb.right() + 12.0;
    let avail = rect.right() - left - 12.0;
    let font = FontId::proportional(tokens::BODY);
    let name = super::viewer::elide(ui, &e.name, &font, avail);
    ui.painter().text(pos2(left, rect.center().y - 11.0), egui::Align2::LEFT_CENTER, name, font, p.text);
    let sub = format!("{}  ·  {}", format::size(e.size), format::ago(frame.lang, now, e.opened_ms));
    ui.painter().text(pos2(left, rect.center().y + 13.0), egui::Align2::LEFT_CENTER, sub, FontId::proportional(13.0), p.text_dim);
    cadcraft_ui_egui::icons::describe_control(ui, &resp, &e.name, None, false);
    if resp.long_touched() || resp.secondary_clicked() {
        RowAction::Menu
    } else if resp.clicked() {
        RowAction::Open
    } else {
        RowAction::None
    }
}

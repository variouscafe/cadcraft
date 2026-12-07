//! Bottom sheets: the open-error sheet and the recent-item actions. A dimmed backdrop (tap to
//! dismiss) and a rounded panel anchored to the bottom, inset-aware.

use egui::{Align2, Color32, FontId, Order, Rect, RichText, Sense, Ui, vec2};

use super::tokens::{self, Palette};
use super::widgets::{ButtonStyle, text_button};
use super::{Frame, UiState};
use crate::open_error::Problem;
use crate::strings::{Key, text};

/// The widest a sheet gets (tablets, landscape).
const MAX_WIDTH: f32 = 560.0;

pub enum Sheet {
    /// A drawing could not be opened.
    OpenError { name: String, problem: Problem, detail: String },
    /// Actions of a recent-list item.
    RecentActions { id: String, name: String },
}

/// What the user chose on a sheet.
enum Choice {
    None,
    Close,
    PickAgain,
    DeleteRecent(String),
}

pub fn show(ui: &mut Ui, state: &mut UiState, frame: Frame) {
    let Some(sheet) = state.sheet.take() else { return };
    let ctx = ui.ctx().clone();
    let screen = ctx.content_rect();
    let p = Palette::get();
    // Backdrop: swallows every tap outside the sheet and closes it.
    let mut backdrop_tapped = false;
    egui::Area::new(ui.scope_id().with("ns_sheet_backdrop")).order(Order::Foreground).fixed_pos(screen.min).show(&ctx, |ui| {
        let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha(140));
        backdrop_tapped = resp.clicked();
    });
    let width = screen.width().min(MAX_WIDTH);
    let mut choice = Choice::None;
    egui::Area::new(ui.scope_id().with("ns_sheet")).order(Order::Tooltip).anchor(Align2::CENTER_BOTTOM, vec2(0.0, 0.0)).show(&ctx, |ui| {
        let margin = egui::Margin {
            left: tokens::GUTTER as i8,
            right: tokens::GUTTER as i8,
            top: 12,
            bottom: (frame.insets.bottom + tokens::GUTTER) as i8,
        };
        egui::Frame::NONE
            .fill(p.screen)
            .stroke(egui::Stroke::new(1.0, p.bar_border))
            .corner_radius(egui::CornerRadius { nw: 20, ne: 20, sw: 0, se: 0 })
            .inner_margin(margin)
            .show(ui, |ui| {
                ui.set_width(width - 2.0 * tokens::GUTTER);
                let handle = Rect::from_center_size(egui::pos2(ui.max_rect().center().x, ui.cursor().top() + 3.0), vec2(36.0, 4.0));
                ui.painter().rect_filled(handle, 2.0, p.bar_border);
                ui.add_space(20.0);
                choice = body(ui, &sheet, frame);
            });
    });
    match choice {
        Choice::None if backdrop_tapped => {}
        Choice::None => state.sheet = Some(sheet),
        Choice::Close => {}
        Choice::PickAgain => state.pick_requested = true,
        Choice::DeleteRecent(id) => state.library.delete(&id),
    }
}

fn body(ui: &mut Ui, sheet: &Sheet, frame: Frame) -> Choice {
    let p = Palette::get();
    let lang = frame.lang;
    match sheet {
        Sheet::OpenError { name, problem, detail } => {
            ui.label(RichText::new(text(lang, problem.title())).font(FontId::proportional(20.0)).color(p.text).strong());
            ui.add_space(4.0);
            ui.label(RichText::new(name).font(FontId::proportional(14.0)).color(p.text_dim));
            ui.add_space(12.0);
            ui.label(RichText::new(text(lang, problem.hint())).font(FontId::proportional(tokens::BODY)).color(p.text));
            if !detail.is_empty() {
                ui.add_space(12.0);
                ui.label(RichText::new(format!("{}: {detail}", text(lang, Key::Details))).font(FontId::proportional(12.0)).color(p.text_dim));
            }
            ui.add_space(20.0);
            if text_button(ui, text(lang, Key::OpenFile), ButtonStyle::Primary, "sheet_pick") {
                return Choice::PickAgain;
            }
            ui.add_space(8.0);
            if text_button(ui, text(lang, Key::Close), ButtonStyle::Plain, "sheet_close") {
                return Choice::Close;
            }
        }
        Sheet::RecentActions { id, name } => {
            ui.label(RichText::new(name).font(FontId::proportional(18.0)).color(p.text).strong());
            ui.add_space(8.0);
            ui.label(RichText::new(text(lang, Key::DeleteRecentHint)).font(FontId::proportional(14.0)).color(p.text_dim));
            ui.add_space(20.0);
            if text_button(ui, text(lang, Key::Delete), ButtonStyle::Danger, "sheet_delete") {
                return Choice::DeleteRecent(id.clone());
            }
            ui.add_space(8.0);
            if text_button(ui, text(lang, Key::Cancel), ButtonStyle::Plain, "sheet_cancel") {
                return Choice::Close;
            }
        }
    }
    Choice::None
}

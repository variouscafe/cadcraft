//! Bottom sheets. One container for all of them: a rounded panel anchored to the bottom,
//! inset-aware, that slides in and out. Modal sheets (errors, recent-item actions) dim the screen
//! and close on a backdrop tap. The panel sheets (layers, layouts) have a drag handle with two
//! heights, half and full, and leave the canvas outside them live. The info sheet is a short
//! panel over the live canvas.

use cadcraft_ui_egui::CadApp;
use egui::{Align2, Color32, FontId, Order, Rect, RichText, Sense, Ui, vec2};

use super::tokens::{self, Palette};
use super::widgets::{ButtonStyle, text_button};
use super::{Frame, UiState, info, layers, layouts};
use crate::open_error::Problem;
use crate::strings::{Key, Lang, text};

/// The widest a sheet gets (tablets, landscape).
const MAX_WIDTH: f32 = 560.0;
/// Slide in/out time, seconds.
const SLIDE_SECS: f64 = 0.2;
/// Share of the screen a half-height panel sheet takes.
const HALF: f32 = 0.55;
/// Height of the drag handle's touch area.
const HANDLE: f32 = 28.0;

pub enum Sheet {
    /// A drawing could not be opened.
    OpenError { name: String, problem: Problem, detail: String },
    /// Actions of a recent-list item.
    RecentActions { id: String, name: String },
    Layers(layers::State),
    Layouts(layouts::State),
    /// The selected object's information.
    Info,
}

impl Sheet {
    /// Modal sheets dim the screen and own every touch.
    pub fn modal(&self) -> bool {
        matches!(self, Self::OpenError { .. } | Self::RecentActions { .. })
    }

    /// Panel sheets have two heights and a list.
    fn panel(&self) -> bool {
        matches!(self, Self::Layers(_) | Self::Layouts(_))
    }
}

/// How the shown sheet moves: its detent and slide animation.
#[derive(Default)]
pub struct SheetView {
    kind: Option<std::mem::Discriminant<Sheet>>,
    pub full: bool,
    opened: f64,
    closing: Option<f64>,
    drag: f32,
    /// The panel's height in the last frame, for the slide distance.
    height: f32,
}

/// What the user chose on a sheet.
enum Choice {
    None,
    Close,
    PickAgain,
    DeleteRecent(String),
    Layer(layers::Action),
    Layout(String),
}

impl UiState {
    /// Show `sheet` (replacing any other) with a slide-in.
    pub fn open_sheet(&mut self, sheet: Sheet) {
        self.sheet = Some(sheet);
        self.sheet_view = SheetView::default();
    }

    /// Slide the sheet out and drop it.
    pub fn close_sheet(&mut self, now: f64) {
        if self.sheet.is_some() && self.sheet_view.closing.is_none() {
            self.sheet_view.closing = Some(now);
        }
    }

    /// A sheet is showing and not on its way out.
    pub fn sheet_open(&self) -> bool {
        self.sheet.is_some() && self.sheet_view.closing.is_none()
    }

    /// A modal sheet is showing (it owns every touch).
    pub fn modal_open(&self) -> bool {
        self.sheet.as_ref().is_some_and(Sheet::modal)
    }
}

fn ease(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0) as f32;
    1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t)
}

pub fn show(app: &mut CadApp, ui: &mut Ui, state: &mut UiState, frame: Frame) {
    let Some(mut sheet) = state.sheet.take() else {
        state.sheet_rect = None;
        return;
    };
    let ctx = ui.ctx().clone();
    let now = ctx.input(|i| i.time);
    let screen = ctx.content_rect();
    let p = Palette::get();
    let view = &mut state.sheet_view;
    // The info sheet follows the selection: nothing selected, nothing to show.
    if matches!(sheet, Sheet::Info) && app.session.selection().is_empty() && view.closing.is_none() {
        view.closing = Some(now);
    }
    let kind = std::mem::discriminant(&sheet);
    if view.kind != Some(kind) {
        *view = SheetView { kind: Some(kind), opened: now, ..SheetView::default() };
    }
    // 0 = in place, 1 = fully below the screen.
    let slide = match view.closing {
        Some(at) => ease((now - at) / SLIDE_SECS),
        None => 1.0 - ease((now - view.opened) / SLIDE_SECS),
    };
    if view.closing.is_some_and(|at| now - at >= SLIDE_SECS) {
        state.sheet_rect = None;
        state.sheet_view = SheetView::default();
        return;
    }
    if slide > 0.0 && slide < 1.0 || view.drag != 0.0 {
        ctx.request_repaint();
    }
    let live = view.closing.is_none();
    // Backdrop of modal sheets: swallows every tap outside the sheet and closes it.
    let mut backdrop_tapped = false;
    if sheet.modal() {
        egui::Area::new(ui.scope_id().with("ns_sheet_backdrop")).order(Order::Foreground).fixed_pos(screen.min).show(&ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha((140.0 * (1.0 - slide)) as u8));
            backdrop_tapped = live && resp.clicked();
        });
    }
    let width = screen.width().min(MAX_WIDTH);
    // The on-screen keyboard (it includes the navigation bar) lifts the sheet.
    let lift = (frame.insets.ime - frame.insets.bottom).max(0.0);
    let full_h = screen.height() - frame.insets.top - 12.0 - lift;
    let target = if view.full { full_h } else { (screen.height() * HALF).min(full_h) };
    let panel_h = ctx.animate_value_with_time(ui.scope_id().with("ns_sheet_h"), target, 0.18);
    // The info sheet floats above the toolbar, so Layers, Layouts and Measure stay reachable.
    let float = matches!(sheet, Sheet::Info);
    let rest = if float { frame.insets.bottom + tokens::TOOLBAR + 8.0 } else { 0.0 };
    let offset = slide * (view.height + rest + 24.0) + view.drag.max(0.0) - lift - rest;
    let mut choice = Choice::None;
    let mut drag_done = None;
    let out = egui::Area::new(ui.scope_id().with("ns_sheet")).order(Order::Tooltip).anchor(Align2::CENTER_BOTTOM, vec2(0.0, offset)).show(&ctx, |ui| {
        let below = if float { 0.0 } else { frame.insets.bottom };
        let margin = egui::Margin { left: tokens::GUTTER as i8, right: tokens::GUTTER as i8, top: 0, bottom: (below + tokens::GUTTER) as i8 };
        let round = if float { 20 } else { 0 };
        egui::Frame::NONE
            .fill(p.screen)
            .stroke(egui::Stroke::new(1.0, p.bar_border))
            .corner_radius(egui::CornerRadius { nw: 20, ne: 20, sw: round, se: round })
            .inner_margin(margin)
            .show(ui, |ui| {
                ui.set_width(width - 2.0 * tokens::GUTTER);
                if sheet.panel() {
                    ui.set_height(panel_h - frame.insets.bottom - tokens::GUTTER);
                }
                ui.add_enabled_ui(live, |ui| {
                    drag_done = handle(ui, view, frame.lang);
                    choice = body(app, ui, &mut sheet, frame, panel_h);
                });
            });
    });
    view.height = out.response.rect.height();
    state.sheet_rect = Some(out.response.rect);
    state.sheet = Some(sheet);
    match drag_done {
        Some(Settle::Close) => state.close_sheet(now),
        Some(Settle::Full) => state.sheet_view.full = true,
        Some(Settle::Half) => state.sheet_view.full = false,
        None => {}
    }
    apply(app, state, choice, backdrop_tapped, now);
}

fn apply(app: &mut CadApp, state: &mut UiState, choice: Choice, backdrop_tapped: bool, now: f64) {
    match choice {
        Choice::None if backdrop_tapped => state.close_sheet(now),
        Choice::None => {}
        Choice::Close => state.close_sheet(now),
        Choice::PickAgain => {
            state.pick_requested = true;
            state.close_sheet(now);
        }
        Choice::DeleteRecent(id) => {
            state.library.delete(&id);
            state.close_sheet(now);
        }
        Choice::Layer(a) => {
            if let Some(Sheet::Layers(st)) = &mut state.sheet {
                layers::apply(app, st, a);
            }
        }
        Choice::Layout(name) => {
            if layouts::switch(app, &name) {
                state.view_moved = false;
                state.close_sheet(now);
            }
        }
    }
}

/// Where a drag of the handle ended up.
enum Settle {
    Close,
    Full,
    Half,
}

/// The drag handle: a pill, dragged up or down to change the detent or dismiss; a tap on a panel
/// sheet's handle toggles half and full.
fn handle(ui: &mut Ui, view: &mut SheetView, lang: Lang) -> Option<Settle> {
    let p = Palette::get();
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HANDLE), Sense::hover());
    let resp = ui.interact(rect, ui.scope_id().with("ns_sheet_handle"), Sense::click_and_drag());
    ui.painter().rect_filled(Rect::from_center_size(rect.center(), vec2(36.0, 4.0)), 2.0, p.bar_border);
    cadcraft_ui_egui::icons::describe_control(ui, &resp, text(lang, Key::SheetHandle), None, false);
    if resp.dragged() {
        view.drag += resp.drag_delta().y;
        return None;
    }
    let moved = std::mem::take(&mut view.drag);
    if resp.drag_stopped() {
        return Some(match (view.full, moved) {
            (true, d) if d > 80.0 => Settle::Half,
            (false, d) if d > 90.0 => Settle::Close,
            (false, d) if d < -50.0 => Settle::Full,
            (true, _) => Settle::Full,
            (false, _) => Settle::Half,
        });
    }
    resp.clicked().then_some(if view.full { Settle::Half } else { Settle::Full })
}

fn title(ui: &mut Ui, label: &str, lang: Lang) -> bool {
    let p = Palette::get();
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), tokens::MIN_TOUCH), Sense::hover());
    let x = Rect::from_min_size(row.right_top() - vec2(tokens::MIN_TOUCH, 0.0), vec2(tokens::MIN_TOUCH, tokens::MIN_TOUCH));
    let font = FontId::proportional(20.0);
    let shown = super::viewer::elide(ui, label, &font, row.width() - tokens::MIN_TOUCH - 8.0);
    ui.painter().text(row.left_center(), Align2::LEFT_CENTER, shown, font, p.text);
    super::widgets::icon_button(ui, x, cadcraft_ui_egui::icons::Icon::Close, text(lang, Key::Close), "sheet_x")
}

fn body(app: &mut CadApp, ui: &mut Ui, sheet: &mut Sheet, frame: Frame, panel_h: f32) -> Choice {
    let p = Palette::get();
    let lang = frame.lang;
    match sheet {
        Sheet::OpenError { name, problem, detail } => {
            ui.label(RichText::new(text(lang, problem.title())).font(FontId::proportional(20.0)).color(p.text).strong());
            ui.add_space(4.0);
            ui.label(RichText::new(name.as_str()).font(FontId::proportional(14.0)).color(p.text_dim));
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
            ui.label(RichText::new(name.as_str()).font(FontId::proportional(18.0)).color(p.text).strong());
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
        Sheet::Layers(st) => {
            if title(ui, text(lang, Key::Layers), lang) {
                return Choice::Close;
            }
            if let Some(a) = layers::body(ui, st, lang, panel_h) {
                return Choice::Layer(a);
            }
        }
        Sheet::Layouts(st) => {
            if title(ui, text(lang, Key::Layouts), lang) {
                return Choice::Close;
            }
            if let Some(name) = layouts::body(ui, st, lang) {
                return Choice::Layout(name);
            }
        }
        Sheet::Info => {
            let (units_d, sel) = match app.session.doc() {
                Ok(d) => (Some(d), app.session.selection()),
                Err(_) => (None, Vec::new()),
            };
            let Some(model) = units_d.and_then(|d| info::build(d, &sel, lang)) else { return Choice::Close };
            if title(ui, &model.title, lang) {
                return Choice::Close;
            }
            info::body(ui, &model, lang);
        }
    }
    Choice::None
}

//! Measuring on screen: the guide banner and result card above the toolbar, and the markers,
//! rubber line and snap preview painted over the canvas.

use cadcraft_engine::doc::Space;
use cadcraft_geom::Vec2;
use cadcraft_ui_egui::CadApp;
use cadcraft_ui_egui::icons::Icon;
use egui::{Align2, Color32, FontId, Order, Painter, Pos2, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};

use super::tokens::{self, Palette};
use super::widgets::{ButtonStyle, text_button};
use super::{Frame, UiState};
use crate::measure::{Measure, Units, between, snapped, texts};
use crate::select::APERTURE_DP;
use crate::strings::{Key, Lang, snap_label, text};
use crate::touch::xf;

const MARK: Color32 = Color32::from_rgb(0xFF, 0xB3, 0x00);

/// World point at the screen position `at`, snapped to the objects within the finger's reach.
pub fn snap_at(app: &CadApp, rect: Rect, at: Pos2) -> Option<(Vec2, Option<&'static str>)> {
    let (_, xf) = xf(app, rect)?;
    let d = app.session.doc().ok()?;
    let aperture = f64::from(APERTURE_DP) * 0.8 / xf.scale.max(1e-12);
    let space: Space = app.session.space();
    Some(snapped(d, &space, app.session.viewport_frozen(), xf.to_world(at), aperture))
}

/// The text copied to the clipboard.
pub fn copy_text(lang: Lang, u: &Units, a: Vec2, b: Vec2) -> String {
    let t = texts(u, &between(a, b));
    format!("{}: {}, ΔX: {}, ΔY: {}, {}: {}", text(lang, Key::MeasureDistance), t.distance, t.dx, t.dy, text(lang, Key::MeasureAngle), t.angle)
}

/// Markers over the canvas. Run right after the canvas is drawn.
pub fn overlay(ui: &mut Ui, app: &CadApp, state: &UiState, frame: Frame) {
    if !state.measure.active() {
        return;
    }
    let Some(rect) = app.canvas.rect else { return };
    let Some((_, xf)) = xf(app, rect) else { return };
    let painter = ui.painter().with_clip_rect(rect);
    let to = |p: Vec2| xf.to_screen(p);
    let finger = state.finger.filter(|f| rect.contains(*f));
    let preview = finger.and_then(|f| snap_at(app, rect, f));
    match state.measure {
        Measure::Off | Measure::First => {}
        Measure::Second(a) => {
            if let Some((p, _)) = preview {
                line(&painter, to(a), to(p));
            }
            marker(&painter, to(a));
        }
        Measure::Done(a, b) => {
            line(&painter, to(a), to(b));
            marker(&painter, to(a));
            marker(&painter, to(b));
        }
    }
    if let Some((p, name)) = preview {
        let at = to(p);
        marker(&painter, at);
        if let Some(name) = name {
            snap_badge(&painter, at, snap_label(frame.lang, name));
        }
    }
}

fn line(p: &Painter, a: Pos2, b: Pos2) {
    p.line_segment([a, b], Stroke::new(3.5, Color32::BLACK.gamma_multiply(0.6)));
    p.line_segment([a, b], Stroke::new(2.0, MARK));
}

/// A crosshair with a ring, readable on light and dark drawings.
fn marker(p: &Painter, at: Pos2) {
    for (w, c) in [(4.0, Color32::BLACK.gamma_multiply(0.6)), (2.0, MARK)] {
        let s = Stroke::new(w, c);
        p.circle_stroke(at, 9.0, s);
        p.line_segment([at - vec2(16.0, 0.0), at + vec2(16.0, 0.0)], s);
        p.line_segment([at - vec2(0.0, 16.0), at + vec2(0.0, 16.0)], s);
    }
}

/// The snap's name above the point, clear of the finger.
fn snap_badge(p: &Painter, at: Pos2, label: &str) {
    if label.is_empty() {
        return;
    }
    let g = p.layout_no_wrap(label.to_owned(), FontId::proportional(14.0), Color32::WHITE);
    let rect = Rect::from_center_size(pos2(at.x, at.y - 52.0), g.size() + vec2(20.0, 12.0));
    p.rect_filled(rect, 8.0, Color32::from_black_alpha(220));
    p.galley(rect.center() - g.size() * 0.5, g, Color32::WHITE);
}

/// What the card asked for.
pub enum Action {
    None,
    /// End measuring.
    End,
    Again,
    Copy(String),
}

/// The card above the toolbar: the prompt while points are missing, the result when done.
pub fn card(app: &CadApp, ui: &mut Ui, state: &mut UiState, frame: Frame) -> Action {
    if !state.measure.active() {
        state.measure_rect = None;
        return Action::None;
    }
    let p = Palette::get();
    let lang = frame.lang;
    let ctx = ui.ctx().clone();
    let width = (ctx.content_rect().width() - 2.0 * tokens::GUTTER).min(520.0);
    let lift = frame.insets.bottom + tokens::TOOLBAR + 10.0;
    let mut action = Action::None;
    let units = app.session.doc().map(Units::of).ok();
    let out = egui::Area::new(ui.scope_id().with("ns_measure")).order(Order::Foreground).anchor(Align2::CENTER_BOTTOM, vec2(0.0, -lift)).show(&ctx, |ui| {
        egui::Frame::NONE.fill(p.screen).stroke(Stroke::new(1.0, p.bar_border)).corner_radius(16).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
            ui.set_width(width - 28.0);
            match (state.measure, units) {
                (Measure::Done(a, b), Some(u)) => result(ui, lang, &u, a, b, &mut action),
                (m, _) => prompt(ui, lang, m, &mut action),
            }
        });
    });
    state.measure_rect = Some(out.response.rect);
    action
}

fn prompt(ui: &mut Ui, lang: Lang, m: Measure, action: &mut Action) {
    let p = Palette::get();
    let key = if matches!(m, Measure::Second(_)) { Key::MeasureSecond } else { Key::MeasureFirst };
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), tokens::MIN_TOUCH), Sense::hover());
    ui.painter().text(row.left_center(), Align2::LEFT_CENTER, text(lang, key), FontId::proportional(tokens::BODY), p.text);
    let x = Rect::from_min_size(row.right_top() - vec2(tokens::MIN_TOUCH, 0.0), vec2(tokens::MIN_TOUCH, tokens::MIN_TOUCH));
    if super::widgets::icon_button(ui, x, Icon::Close, text(lang, Key::Done), "measure_end") {
        *action = Action::End;
    }
}

fn result(ui: &mut Ui, lang: Lang, u: &Units, a: Vec2, b: Vec2, action: &mut Action) {
    let p = Palette::get();
    let t = texts(u, &between(a, b));
    ui.label(RichText::new(text(lang, Key::MeasureDistance)).font(FontId::proportional(13.0)).color(p.text_dim));
    ui.label(RichText::new(&t.distance).font(FontId::proportional(28.0)).color(p.text).strong());
    ui.add_space(6.0);
    egui::Grid::new(ui.scope_id().with("measure_rows")).num_columns(2).min_col_width(56.0).spacing(vec2(12.0, 4.0)).show(ui, |ui| {
        for (label, value) in [("ΔX", &t.dx), ("ΔY", &t.dy), (text(lang, Key::MeasureAngle), &t.angle)] {
            ui.label(RichText::new(label).font(FontId::proportional(14.0)).color(p.text_dim));
            ui.label(RichText::new(value).font(FontId::proportional(tokens::BODY)).color(p.text));
            ui.end_row();
        }
    });
    ui.add_space(10.0);
    ui.columns(3, |cols| {
        if text_button(&mut cols[0], text(lang, Key::Copy), ButtonStyle::Plain, "measure_copy") {
            *action = Action::Copy(copy_text(lang, u, a, b));
        }
        if text_button(&mut cols[1], text(lang, Key::MeasureAgain), ButtonStyle::Primary, "measure_again") {
            *action = Action::Again;
        }
        if text_button(&mut cols[2], text(lang, Key::Done), ButtonStyle::Plain, "measure_done") {
            *action = Action::End;
        }
    });
}


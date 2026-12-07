//! The viewer screen: top bar, full-width canvas, bottom toolbar, all inset-aware.

use cadcraft_engine::View;
use cadcraft_ui_egui::CadApp;
use cadcraft_ui_egui::canvas;
use cadcraft_ui_egui::icons::Icon;
use egui::{Align2, FontId, Rect, Ui, pos2, vec2};

use super::sheet::Sheet;
use super::tokens::{self, Palette};
use super::widgets::{icon_button, toolbar_item};
use super::{Frame, Screen, UiState, actions, measure_bar};
use crate::strings::{Key, text};

/// Toolbar entries: icon, label, and whether tapping works yet.
const ITEMS: [(Icon, Key); 5] = [
    (Icon::ZoomExtents, Key::Fit),
    (Icon::Layers, Key::Layers),
    (Icon::Switcher, Key::Layouts),
    (Icon::Distance, Key::Measure),
    (Icon::Menu, Key::More),
];

pub fn show(app: &mut CadApp, ui: &mut Ui, state: &mut UiState, frame: Frame) {
    let p = Palette::get();
    let i = frame.insets;
    let bar_frame = egui::Frame::NONE.fill(p.bar);
    egui::Panel::top("ns_top").exact_size(i.top + tokens::TOP_BAR).frame(bar_frame).show(ui, |ui| top_bar(app, ui, state, frame));
    egui::Panel::bottom("ns_bottom").exact_size(i.bottom + tokens::TOOLBAR).frame(bar_frame).show(ui, |ui| toolbar(app, ui, state, frame));
    egui::CentralPanel::default().frame(egui::Frame::NONE.fill(cadcraft_ui_egui::theme::Tokens::get().canvas)).show(ui, |ui| {
        if app.session.docs.is_empty() {
            state.screen = Screen::Start;
        } else {
            // A turned screen (portrait <-> landscape) fits the drawing again, unless the user
            // has moved the view: then the center and the on-screen scale stay.
            let landscape = ui.available_width() > ui.available_height();
            let height = ui.available_height();
            if state.landscape.is_some_and(|was| was != landscape) {
                match state.canvas_height.filter(|_| state.view_moved) {
                    Some(old) if old > 1.0 && height > 1.0 => keep_scale(app, height / old),
                    _ => app.canvas.zoom_pending = true,
                }
            }
            state.landscape = Some(landscape);
            state.canvas_height = Some(height);
            canvas::show(app, ui);
            measure_bar::overlay(ui, app, state, frame);
        }
    });
}

/// Scale the view height by `ratio` (new canvas height / old): the same drawing size on screen.
fn keep_scale(app: &mut CadApp, ratio: f32) {
    if let Ok(st) = app.session.state_mut() {
        let v = st.view();
        st.set_view_quiet(View { height: v.height * f64::from(ratio), ..v });
    }
}

fn top_bar(app: &mut CadApp, ui: &mut Ui, state: &mut UiState, frame: Frame) {
    let p = Palette::get();
    let r = ui.max_rect();
    let i = frame.insets;
    let row = Rect::from_min_max(pos2(r.left() + i.left, r.top() + i.top), pos2(r.right() - i.right, r.bottom()));
    let back = Rect::from_min_size(pos2(row.left() + 4.0, row.top() + 4.0), vec2(tokens::MIN_TOUCH, tokens::MIN_TOUCH));
    let more = Rect::from_min_size(pos2(row.right() - 4.0 - tokens::MIN_TOUCH, row.top() + 4.0), vec2(tokens::MIN_TOUCH, tokens::MIN_TOUCH));
    if icon_button(ui, back, Icon::ChevronLeft, text(frame.lang, Key::Back), "top_back") {
        actions::close_drawing(app, state);
    }
    if icon_button(ui, more, Icon::Menu, text(frame.lang, Key::More), "top_more") {
        actions::open_more(state);
    }
    let title = app.session.docs.get(app.session.active).map(|d| d.title.clone()).filter(|t| !t.is_empty());
    let title = title.unwrap_or_else(|| text(frame.lang, Key::Untitled).to_owned());
    let (left, right) = (back.right() + 4.0, more.left() - 4.0);
    let font = FontId::proportional(tokens::TITLE);
    ui.painter().with_clip_rect(Rect::from_min_max(pos2(left, row.top()), pos2(right, row.bottom()))).text(
        pos2(left, row.center().y),
        Align2::LEFT_CENTER,
        elide(ui, &title, &font, right - left),
        font,
        p.text,
    );
}

/// `s`, cut with an ellipsis so it fits `width` points.
pub(super) fn elide(ui: &Ui, s: &str, font: &FontId, width: f32) -> String {
    let fits = |t: &str| ui.painter().layout_no_wrap(t.to_owned(), font.clone(), egui::Color32::WHITE).size().x <= width;
    if fits(s) {
        return s.to_owned();
    }
    let chars: Vec<char> = s.chars().collect();
    let mut n = chars.len();
    while n > 1 {
        n -= 1;
        let cut: String = chars[..n].iter().collect::<String>() + "…";
        if fits(&cut) {
            return cut;
        }
    }
    "…".to_owned()
}

fn toolbar(app: &mut CadApp, ui: &mut Ui, state: &mut UiState, frame: Frame) {
    let r = ui.max_rect();
    let i = frame.insets;
    let row = Rect::from_min_max(pos2(r.left() + i.left, r.top()), pos2(r.right() - i.right - state.side_reserved, r.top() + tokens::TOOLBAR));
    let w = row.width() / ITEMS.len() as f32;
    for (n, (icon, key)) in ITEMS.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(row.left() + w * n as f32, row.top()), vec2(w, tokens::TOOLBAR));
        let active = match key {
            Key::Layers => matches!(state.sheet, Some(Sheet::Layers(_))) && state.sheet_open(),
            Key::Layouts => matches!(state.sheet, Some(Sheet::Layouts(_))) && state.sheet_open(),
            Key::Measure => state.measure.active(),
            _ => false,
        };
        if toolbar_item(ui, cell, *icon, text(frame.lang, *key), active, &format!("tool_{n}")) {
            let now = ui.input(|i| i.time);
            match key {
                Key::Layers => actions::toggle_layers(app, state, now),
                Key::Layouts => actions::toggle_layouts(app, state, now),
                Key::Measure => actions::toggle_measure(app, state),
                Key::Fit => {
                    state.view_moved = false;
                    if let Err(e) = app.run("zoom.extents", serde_json::json!({})) {
                        log::warn!("zoom.extents failed: {e}");
                    }
                }
                Key::More => actions::open_more(state),
                _ => {}
            }
        }
    }
}

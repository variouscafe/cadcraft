//! The layer sheet: search, a switch per layer, frozen marks, "all on". The list is read once
//! when the sheet opens (the engine's `layer` command scans the drawing for used layers) and
//! kept in step locally after each change.

use cadcraft_ui_egui::CadApp;
use egui::{Align2, Color32, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::tokens::{self, Palette};
use crate::strings::{Key, Lang, layer_count, text};

/// Height of one layer row (48dp touch target plus breathing room).
const ROW: f32 = 56.0;

#[derive(Clone, Debug, PartialEq)]
pub struct LayerRow {
    pub name: String,
    pub on: bool,
    pub frozen: bool,
    pub rgb: [u8; 3],
}

#[derive(Default)]
pub struct State {
    pub rows: Vec<LayerRow>,
    pub query: String,
}

/// What the user did in the list.
pub enum Action {
    Toggle(String, bool),
    AllOn,
}

/// Read the drawing's layers through the engine's `layer` command.
pub fn load(app: &mut CadApp) -> State {
    let rows = match app.run("layer", json!({})) {
        Ok(v) => parse(&v),
        Err(e) => {
            log::warn!("layer list failed: {e}");
            Vec::new()
        }
    };
    State { rows, query: String::new() }
}

/// The rows of a `layer` command result.
pub fn parse(v: &Value) -> Vec<LayerRow> {
    let Some(list) = v.get("layers").and_then(Value::as_array) else { return Vec::new() };
    list.iter()
        .filter_map(|l| {
            let name = l.get("name")?.as_str()?.to_owned();
            let hex = l.get("colorRgb").and_then(Value::as_str).unwrap_or("#ffffff");
            let rgb = cadcraft_engine::doc::color::Rgb::parse_hex(hex).map_or([255; 3], |c| [c.0, c.1, c.2]);
            Some(LayerRow { name, on: l.get("on").and_then(Value::as_bool).unwrap_or(true), frozen: l.get("frozen").and_then(Value::as_bool).unwrap_or(false), rgb })
        })
        .collect()
}

/// The indexes of the rows whose name contains `query` (case-insensitive); all when it is empty.
pub fn matching(rows: &[LayerRow], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    (0..rows.len()).filter(|&i| q.is_empty() || rows[i].name.to_lowercase().contains(&q)).collect()
}

/// Apply `a` to the engine and, when it worked, to the local list.
pub fn apply(app: &mut CadApp, st: &mut State, a: Action) {
    match a {
        Action::Toggle(name, on) => {
            if let Err(e) = app.run("layer.set", json!({ "name": name, "on": on })) {
                log::warn!("layer.set failed: {e}");
                return;
            }
            if let Some(r) = st.rows.iter_mut().find(|r| r.name == name) {
                r.on = on;
            }
        }
        Action::AllOn => {
            if let Err(e) = app.run("layon", json!({})) {
                log::warn!("layon failed: {e}");
                return;
            }
            st.rows.iter_mut().for_each(|r| r.on = true);
        }
    }
}

/// The sheet's content below the header: summary and "all on", search, the list. `height` is
/// what is left for the list.
pub fn body(ui: &mut Ui, st: &mut State, lang: Lang, height: f32) -> Option<Action> {
    let p = Palette::get();
    let on = st.rows.iter().filter(|r| r.on).count();
    let mut action = None;
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), tokens::MIN_TOUCH), Sense::hover());
    ui.painter().text(row.left_center(), Align2::LEFT_CENTER, layer_count(lang, st.rows.len(), on), FontId::proportional(14.0), p.text_dim);
    let all_on = on == st.rows.len();
    let hit = Rect::from_min_size(row.right_top() - vec2(112.0, 0.0), vec2(112.0, tokens::MIN_TOUCH));
    let resp = ui.interact(hit, ui.scope_id().with("all_on"), Sense::click());
    let ink = if all_on { p.text_dim } else { p.accent };
    ui.painter().text(hit.right_center(), Align2::RIGHT_CENTER, text(lang, Key::AllOn), FontId::proportional(tokens::BODY), ink);
    cadcraft_ui_egui::icons::describe_control(ui, &resp, text(lang, Key::AllOn), None, false);
    if resp.clicked() && !all_on {
        action = Some(Action::AllOn);
    }
    search_box(ui, st, lang);
    ui.add_space(6.0);
    let shown = matching(&st.rows, &st.query);
    if shown.is_empty() {
        ui.add_space(24.0);
        ui.vertical_centered(|ui| ui.label(RichText::new(text(lang, Key::NoLayerMatch)).font(FontId::proportional(tokens::BODY)).color(p.text_dim)));
        return action;
    }
    ScrollArea::vertical().max_height((height - 100.0).max(ROW * 2.0)).auto_shrink([false, false]).show_rows(ui, ROW, shown.len(), |ui, range| {
        for n in range {
            let row = &st.rows[shown[n]];
            if let Some(on) = layer_row(ui, row, lang, n) {
                action = Some(Action::Toggle(row.name.clone(), on));
            }
        }
    });
    action
}

fn search_box(ui: &mut Ui, st: &mut State, lang: Lang) {
    let p = Palette::get();
    egui::Frame::NONE.fill(p.card).corner_radius(tokens::RADIUS).inner_margin(egui::Margin::symmetric(12, 0)).show(ui, |ui| {
        ui.set_min_height(tokens::MIN_TOUCH);
        ui.set_width(ui.available_width());
        ui.add_sized(
            [ui.available_width(), tokens::MIN_TOUCH],
            egui::TextEdit::singleline(&mut st.query)
                .hint_text(RichText::new(text(lang, Key::LayerSearch)).color(p.text_dim))
                .font(FontId::proportional(tokens::BODY))
                .text_color(p.text)
                .align(egui::Align2::LEFT_CENTER)
                .frame(egui::Frame::NONE),
        );
    });
}

/// One row: swatch, name, frozen chip, switch. Returns the new state when it was tapped.
fn layer_row(ui: &mut Ui, row: &LayerRow, lang: Lang, n: usize) -> Option<bool> {
    let p = Palette::get();
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let resp = ui.interact(rect, ui.scope_id().with(("layer_row", n, &row.name)), Sense::click());
    if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, tokens::RADIUS, p.card_hover);
    }
    let mid = rect.center().y;
    let swatch = pos2(rect.left() + 14.0, mid);
    let [r, g, b] = row.rgb;
    ui.painter().circle_filled(swatch, 10.0, Color32::from_rgb(r, g, b));
    ui.painter().circle_stroke(swatch, 10.0, Stroke::new(1.0, p.text_dim));
    let switch = Rect::from_center_size(pos2(rect.right() - 30.0, mid), vec2(52.0, 32.0));
    let mut right = switch.left() - 8.0;
    if row.frozen {
        let chip = chip(ui, text(lang, Key::LayerFrozen), pos2(right, mid));
        right = chip.left() - 8.0;
    }
    let ink = if row.on { p.text } else { p.text_dim };
    let font = FontId::proportional(tokens::BODY);
    let left = rect.left() + 34.0;
    let name = super::viewer::elide(ui, &row.name, &font, (right - left).max(20.0));
    ui.painter().text(pos2(left, mid), Align2::LEFT_CENTER, name, font, ink);
    paint_switch(ui, switch, row.on);
    cadcraft_ui_egui::icons::describe_control(ui, &resp, &row.name, Some(row.on), false);
    resp.clicked().then_some(!row.on)
}

/// A small label chip whose right edge is at `at.x`; returns its rect.
fn chip(ui: &Ui, label: &str, at: egui::Pos2) -> Rect {
    let p = Palette::get();
    let galley = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(tokens::CAPTION), p.text);
    let rect = Rect::from_min_size(pos2(at.x - galley.size().x - 14.0, at.y - 11.0), vec2(galley.size().x + 14.0, 22.0));
    ui.painter().rect_filled(rect, 11.0, p.card);
    ui.painter().rect_stroke(rect, 11.0, Stroke::new(1.0, p.bar_border), egui::StrokeKind::Inside);
    ui.painter().galley(pos2(rect.left() + 7.0, rect.center().y - galley.size().y * 0.5), galley, p.text);
    rect
}

/// The on/off switch (drawn; the whole row is the touch target).
fn paint_switch(ui: &Ui, rect: Rect, on: bool) {
    let p = Palette::get();
    let (track, knob) = if on { (super::widgets::darken(p.accent, 0.75), Color32::WHITE) } else { (p.card_hover, p.text_dim) };
    ui.painter().rect_filled(rect, 16.0, track);
    ui.painter().rect_stroke(rect, 16.0, Stroke::new(1.0, if on { track } else { p.text_dim }), egui::StrokeKind::Inside);
    let x = if on { rect.right() - 16.0 } else { rect.left() + 16.0 };
    ui.painter().circle_filled(pos2(x, rect.center().y), 11.0, knob);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str) -> LayerRow {
        LayerRow { name: name.into(), on: true, frozen: false, rgb: [255; 3] }
    }

    #[test]
    fn parse_reads_the_layer_command_result() {
        let v = json!({ "layers": [
            { "name": "0", "on": true, "frozen": false, "colorRgb": "#ffffff" },
            { "name": "WALL", "on": false, "frozen": true, "colorRgb": "#ff0000" },
            { "bogus": 1 }
        ]});
        let rows = parse(&v);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1], LayerRow { name: "WALL".into(), on: false, frozen: true, rgb: [255, 0, 0] });
        assert!(parse(&json!({})).is_empty());
    }

    #[test]
    fn search_is_a_case_insensitive_substring_match() {
        let rows = vec![row("WALL"), row("Wall-Inner"), row("DOOR"), row("0")];
        assert_eq!(matching(&rows, ""), vec![0, 1, 2, 3]);
        assert_eq!(matching(&rows, " wall "), vec![0, 1]);
        assert_eq!(matching(&rows, "oo"), vec![2]);
        assert!(matching(&rows, "zzz").is_empty());
    }
}

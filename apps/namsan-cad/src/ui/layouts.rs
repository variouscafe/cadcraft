//! The layout sheet: Model and each paper-space layout, the current one marked.

use cadcraft_ui_egui::CadApp;
use egui::{Align2, FontId, ScrollArea, Sense, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::tokens::{self, Palette};
use crate::strings::{Key, Lang, text};

const ROW: f32 = 56.0;

/// One tab: `name` as `layout.set` takes it ("Model" for model space).
#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub name: String,
    pub current: bool,
}

#[derive(Default)]
pub struct State {
    pub tabs: Vec<Tab>,
}

/// Model first, then the layouts in tab order (`layout.list` sorts them).
pub fn load(app: &mut CadApp) -> State {
    let model_current = app.session.layout_space() == cadcraft_engine::doc::Space::Model;
    let mut tabs = vec![Tab { name: "Model".into(), current: model_current }];
    match app.run("layout.list", json!({})) {
        Ok(v) => tabs.extend(parse(&v)),
        Err(e) => log::warn!("layout.list failed: {e}"),
    }
    State { tabs }
}

/// The paper layouts of a `layout.list` result.
pub fn parse(v: &Value) -> Vec<Tab> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|l| Some(Tab { name: l.get("name")?.as_str()?.to_owned(), current: l.get("current").and_then(Value::as_bool).unwrap_or(false) }))
                .collect()
        })
        .unwrap_or_default()
}

/// Switch to `name` and fit the drawing. Whether it worked.
pub fn switch(app: &mut CadApp, name: &str) -> bool {
    if let Err(e) = app.run("layout.set", json!({ "name": name })) {
        log::warn!("layout.set failed: {e}");
        return false;
    }
    if let Err(e) = app.run("zoom.extents", json!({})) {
        log::warn!("zoom.extents failed: {e}");
    }
    true
}

/// The list; returns the tab that was tapped.
pub fn body(ui: &mut Ui, st: &State, lang: Lang) -> Option<String> {
    let p = Palette::get();
    let mut chosen = None;
    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for (n, tab) in st.tabs.iter().enumerate() {
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
            let resp = ui.interact(rect, ui.scope_id().with(("layout_row", n)), Sense::click());
            if tab.current {
                ui.painter().rect_filled(rect, tokens::RADIUS, p.card);
            }
            if resp.is_pointer_button_down_on() {
                ui.painter().rect_filled(rect, tokens::RADIUS, p.card_hover);
            }
            let label = if n == 0 { text(lang, Key::ModelTab) } else { tab.name.as_str() };
            let right = if tab.current { rect.right() - 90.0 } else { rect.right() - 12.0 };
            let font = FontId::proportional(tokens::BODY);
            let shown = super::viewer::elide(ui, label, &font, right - rect.left() - 16.0);
            ui.painter().text(pos2(rect.left() + 16.0, rect.center().y), Align2::LEFT_CENTER, shown, font, p.text);
            if tab.current {
                ui.painter().text(pos2(rect.right() - 16.0, rect.center().y), Align2::RIGHT_CENTER, text(lang, Key::LayoutCurrent), FontId::proportional(14.0), p.accent);
            }
            cadcraft_ui_egui::icons::describe_control(ui, &resp, label, Some(tab.current), false);
            if resp.clicked() {
                chosen = Some(tab.name.clone());
            }
        }
    });
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reads_the_layout_list() {
        let v = json!([{ "name": "Layout1", "current": true }, { "name": "Layout2" }, { "x": 1 }]);
        assert_eq!(parse(&v), vec![Tab { name: "Layout1".into(), current: true }, Tab { name: "Layout2".into(), current: false }]);
        assert!(parse(&json!(null)).is_empty());
    }
}

//! The object-info sheet: what the selected object is, in the drawing's units.

use cadcraft_engine::doc::{Drawing, Entity, EntityKind, Handle};
use cadcraft_engine::properties::describe;
use cadcraft_geom::Polyline;
use egui::{Color32, FontId, RichText, Stroke, Ui, vec2};

use super::tokens::{self, Palette};
use crate::measure::Units;
use crate::strings::{Key, Lang, objects_selected, text, type_label};

/// Longest text content shown.
const TEXT_CHARS: usize = 240;

pub struct Model {
    /// The object type (or "3 objects selected").
    pub title: String,
    /// Label and value rows, in order.
    pub rows: Vec<(String, String)>,
    /// The object's effective colour, for the swatch.
    pub swatch: Option<[u8; 3]>,
}

/// The sheet's content for the selected `handles`; `None` when none of them exist.
pub fn build(d: &Drawing, handles: &[Handle], lang: Lang) -> Option<Model> {
    let ents: Vec<&Entity> = handles.iter().filter_map(|h| d.entity(*h).map(|e| &**e)).collect();
    let first = *ents.first()?;
    let units = Units::of(d);
    if ents.len() > 1 {
        let mut rows = Vec::new();
        for t in describe(d, handles, None).types {
            rows.push((type_label(lang, t.name), t.count.to_string()));
        }
        return Some(Model { title: objects_selected(lang, ents.len()), rows, swatch: None });
    }
    let mut rows = vec![(text(lang, Key::InfoType).to_owned(), type_label(lang, first.kind.type_name())), (text(lang, Key::InfoHandle).to_owned(), first.handle.hex())];
    let general = describe(d, handles, None);
    let shown = |key: &str| general.groups.iter().flat_map(|g| g.rows.iter()).find(|r| r.key == key).map(|r| r.display.clone());
    for (key, k) in [("layer", Key::InfoLayer), ("color", Key::InfoColor), ("linetype", Key::InfoLinetype), ("lineweight", Key::InfoLineweight)] {
        if let Some(v) = shown(key) {
            rows.push((text(lang, k).to_owned(), v));
        }
    }
    rows.extend(measures(first, &units, lang));
    Some(Model { title: type_label(lang, first.kind.type_name()), rows, swatch: Some(effective_rgb(d, first)) })
}

/// The colour the object draws in.
fn effective_rgb(d: &Drawing, e: &Entity) -> [u8; 3] {
    use cadcraft_engine::doc::color::Color;
    let layer = d.layer(&e.common.layer).map_or(Color::Index(7), |l| l.color);
    let c = e.common.color.resolve(layer, Color::Index(7));
    [c.0, c.1, c.2]
}

/// The type-specific rows: length, area, radius, block name, text.
fn measures(e: &Entity, u: &Units, lang: Lang) -> Vec<(String, String)> {
    let l = |k: Key| text(lang, k).to_owned();
    let mut rows = Vec::new();
    match &e.kind {
        EntityKind::Line(x) => {
            rows.push((l(Key::InfoLength), u.length(x.a.xy().dist(x.b.xy()))));
            rows.push((l(Key::InfoAngle), u.angle(x.a.xy().angle_to(x.b.xy()).to_degrees().rem_euclid(360.0))));
        }
        EntityKind::Circle(x) => {
            rows.push((l(Key::InfoRadius), u.length(x.radius)));
            rows.push((l(Key::InfoDiameter), u.length(x.radius * 2.0)));
            rows.push((l(Key::InfoArea), u.area(x.radius * x.radius * cadcraft_geom::PI)));
        }
        EntityKind::Arc(x) => {
            let sweep = cadcraft_geom::ccw_sweep(x.start, x.end);
            rows.push((l(Key::InfoRadius), u.length(x.radius)));
            rows.push((l(Key::InfoLength), u.length(x.radius * sweep)));
            rows.push((l(Key::InfoAngle), u.angle(sweep.to_degrees())));
        }
        EntityKind::LwPolyline(p) => {
            let pl = Polyline { vertices: p.vertices.clone(), closed: p.closed };
            rows.push((l(Key::InfoLength), u.length(pl.len())));
            if p.closed {
                rows.push((l(Key::InfoArea), u.area(pl.area().abs())));
            }
            rows.push((l(Key::InfoVertices), p.vertices.len().to_string()));
        }
        EntityKind::Text(t) => rows.push((l(Key::InfoText), clip(&t.value))),
        EntityKind::MText(t) => rows.push((l(Key::InfoText), clip(&plain_mtext(&t.contents)))),
        EntityKind::Insert(i) => rows.push((l(Key::InfoBlock), i.block.clone())),
        _ => {}
    }
    rows
}

fn clip(s: &str) -> String {
    let s = s.trim();
    if s.chars().count() <= TEXT_CHARS {
        return s.to_owned();
    }
    s.chars().take(TEXT_CHARS).collect::<String>() + "…"
}

/// MText contents without formatting codes: paragraph breaks become spaces, `{`/`}` and
/// `\X...;` codes (fonts, colours, heights) are dropped.
pub fn plain_mtext(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '{' | '}' => {}
            '\\' => match it.next() {
                Some('P' | 'p') => out.push(' '),
                Some('~') => out.push(' '),
                Some(code @ ('f' | 'F' | 'c' | 'C' | 'H' | 'h' | 'T' | 't' | 'Q' | 'q' | 'W' | 'w' | 'A' | 'a' | 'S' | 's' | 'L' | 'l' | 'O' | 'o' | 'K' | 'k')) => {
                    // Codes with an argument run to the next ';'. \S stacks keep their text.
                    let arg: String = it.by_ref().take_while(|c| *c != ';').collect();
                    if matches!(code, 'S' | 's') {
                        out.push_str(&arg.replace(['^', '/', '#'], "/"));
                    }
                }
                Some(other) => out.push(other),
                None => {}
            },
            c => out.push(c),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Draw the rows (the header is the sheet's).
/// `max_h` is the tallest the list may get before it scrolls.
pub fn body(ui: &mut Ui, m: &Model, lang: Lang, max_h: f32) {
    let p = Palette::get();
    egui::ScrollArea::vertical().auto_shrink([false, true]).max_height(max_h).show(ui, |ui| {
        egui::Grid::new(ui.scope_id().with("info_grid")).num_columns(2).min_col_width(112.0).spacing(vec2(12.0, 10.0)).show(ui, |ui| {
            for (label, value) in &m.rows {
                ui.label(RichText::new(label).font(FontId::proportional(14.0)).color(p.text_dim));
                ui.horizontal(|ui| {
                    if label == text(lang, Key::InfoColor)
                        && let Some([r, g, b]) = m.swatch
                    {
                        let (rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), 8.0, Color32::from_rgb(r, g, b));
                        ui.painter().circle_stroke(rect.center(), 8.0, Stroke::new(1.0, p.text_dim));
                    }
                    ui.add(egui::Label::new(RichText::new(value).font(FontId::proportional(tokens::BODY)).color(p.text)).wrap());
                });
                ui.end_row();
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mtext_codes_are_stripped() {
        assert_eq!(plain_mtext("{\\fArial|b0;Hello}\\Pworld"), "Hello world");
        assert_eq!(plain_mtext("\\H2.5;Big \\C1;red"), "Big red");
        assert_eq!(plain_mtext("plain"), "plain");
    }

    #[test]
    fn long_text_is_cut() {
        assert!(clip(&"x".repeat(1000)).chars().count() <= TEXT_CHARS + 1);
    }
}

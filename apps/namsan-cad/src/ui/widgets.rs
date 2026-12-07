//! Touch widgets: icon buttons for the bars and big buttons for the start screen.

use cadcraft_ui_egui::icons::{self, Icon};
use egui::{Align2, FontId, Rect, Sense, Ui, pos2, vec2};

use super::tokens::{self, Palette};

/// An icon button of at least 48dp that fills `rect`; returns whether it was tapped.
pub fn icon_button(ui: &mut Ui, rect: Rect, icon: Icon, name: &str, id: &str) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let p = Palette::get();
    if resp.is_pointer_button_down_on() {
        ui.painter().circle_filled(rect.center(), tokens::MIN_TOUCH * 0.5, p.card_hover);
    }
    let side = tokens::ICON;
    icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(side, side)), icon, false);
    icons::describe_control(ui, &resp, name, None, false);
    resp.clicked()
}

/// A toolbar cell: icon above a label, centred in `rect`. `active` tints it with the accent.
pub fn toolbar_item(ui: &mut Ui, rect: Rect, icon: Icon, label: &str, active: bool, id: &str) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let p = Palette::get();
    if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect.shrink2(vec2(4.0, 4.0)), tokens::RADIUS, p.card_hover);
    }
    let icon_rect = Rect::from_center_size(pos2(rect.center().x, rect.top() + 10.0 + tokens::ICON * 0.5), vec2(tokens::ICON, tokens::ICON));
    icons::paint(ui.painter(), icon_rect, icon, false);
    let color = if active { p.accent } else { p.text };
    ui.painter().text(pos2(rect.center().x, icon_rect.bottom() + 4.0), Align2::CENTER_TOP, label, FontId::proportional(tokens::CAPTION), color);
    icons::describe_control(ui, &resp, label, None, false);
    resp.clicked()
}

/// A full-width start-screen button (56dp high). `primary` fills it with the accent colour.
pub fn big_button(ui: &mut Ui, label: &str, icon: Icon, primary: bool, id: &str) -> bool {
    let p = Palette::get();
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 56.0), Sense::hover());
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let fill = match (primary, resp.is_pointer_button_down_on()) {
        (true, false) => darken(p.accent, 0.75),
        (true, true) => darken(p.accent, 0.6),
        (false, false) => p.card,
        (false, true) => p.card_hover,
    };
    ui.painter().rect_filled(rect, tokens::RADIUS, fill);
    let ink = if primary { p.on_accent } else { p.text };
    let font = FontId::proportional(tokens::BODY);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, ink);
    let total = tokens::ICON + 12.0 + galley.size().x;
    let x0 = rect.center().x - total * 0.5;
    icons::paint(ui.painter(), Rect::from_min_size(pos2(x0, rect.center().y - tokens::ICON * 0.5), vec2(tokens::ICON, tokens::ICON)), icon, false);
    ui.painter().galley(pos2(x0 + tokens::ICON + 12.0, rect.center().y - galley.size().y * 0.5), galley, ink);
    icons::describe_control(ui, &resp, label, None, false);
    resp.clicked()
}

/// `c` with its colour channels scaled by `k` (opaque), so white text on it has 4.5:1 contrast.
pub fn darken(c: egui::Color32, k: f32) -> egui::Color32 {
    let f = |v: u8| (f32::from(v) * k).round().clamp(0.0, 255.0) as u8;
    egui::Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

/// How a [`text_button`] looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Plain,
    /// Destructive (delete).
    Danger,
}

/// A full-width 48dp text button for sheets; returns whether it was tapped.
pub fn text_button(ui: &mut Ui, label: &str, style: ButtonStyle, id: &str) -> bool {
    let p = Palette::get();
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), tokens::MIN_TOUCH), Sense::hover());
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let down = resp.is_pointer_button_down_on();
    let (fill, ink) = match style {
        ButtonStyle::Primary => (darken(p.accent, if down { 0.6 } else { 0.75 }), p.on_accent),
        ButtonStyle::Plain => (if down { p.card_hover } else { p.card }, p.text),
        ButtonStyle::Danger => (if down { darken(tokens::DANGER, 0.8) } else { tokens::DANGER }, egui::Color32::WHITE),
    };
    ui.painter().rect_filled(rect, tokens::RADIUS, fill);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(tokens::BODY), ink);
    icons::describe_control(ui, &resp, label, None, false);
    resp.clicked()
}

/// The on/off switch (drawn; the whole row is the touch target).
pub fn paint_switch(ui: &Ui, rect: Rect, on: bool) {
    use egui::{Color32, Stroke};
    let p = Palette::get();
    let (track, knob) = if on { (darken(p.accent, 0.75), Color32::WHITE) } else { (p.card_hover, p.text_dim) };
    ui.painter().rect_filled(rect, 16.0, track);
    ui.painter().rect_stroke(rect, 16.0, Stroke::new(1.0, if on { track } else { p.text_dim }), egui::StrokeKind::Inside);
    let x = if on { rect.right() - 16.0 } else { rect.left() + 16.0 };
    ui.painter().circle_filled(pos2(x, rect.center().y), 11.0, knob);
}

/// A menu row (56dp): icon, label, and an optional chevron; returns whether it was tapped.
pub fn menu_row(ui: &mut Ui, icon: Icon, label: &str, chevron: bool, id: &str) -> bool {
    let p = Palette::get();
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, tokens::RADIUS, p.card_hover);
    }
    let mid = rect.center().y;
    icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.left() + 20.0, mid), vec2(tokens::ICON, tokens::ICON)), icon, false);
    ui.painter().text(pos2(rect.left() + 56.0, mid), Align2::LEFT_CENTER, label, FontId::proportional(tokens::BODY), p.text);
    if chevron {
        icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.right() - 20.0, mid), vec2(tokens::ICON, tokens::ICON)), Icon::ChevronRight, false);
    }
    icons::describe_control(ui, &resp, label, None, false);
    resp.clicked()
}

/// A row of exclusive choices (48dp high); returns the value tapped when it is not the current one.
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, id: &str, options: &[(T, &str)], current: T) -> Option<T> {
    let p = Palette::get();
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), tokens::MIN_TOUCH), Sense::hover());
    let w = rect.width() / options.len().max(1) as f32;
    let mut chosen = None;
    for (n, (value, label)) in options.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(rect.left() + w * n as f32, rect.top()), vec2(w, rect.height()));
        let resp = ui.interact(cell, ui.scope_id().with((id, n)), Sense::click());
        let on = *value == current;
        let fill = match (on, resp.is_pointer_button_down_on()) {
            (true, _) => darken(p.accent, 0.75),
            (false, true) => p.card_hover,
            (false, false) => p.card,
        };
        let r = tokens::RADIUS;
        let round = egui::CornerRadius {
            nw: if n == 0 { r } else { 0 },
            sw: if n == 0 { r } else { 0 },
            ne: if n + 1 == options.len() { r } else { 0 },
            se: if n + 1 == options.len() { r } else { 0 },
        };
        ui.painter().rect_filled(cell, round, fill);
        ui.painter().rect_stroke(cell, round, egui::Stroke::new(1.0, p.bar_border), egui::StrokeKind::Inside);
        let ink = if on { p.on_accent } else { p.text };
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, *label, FontId::proportional(14.0), ink);
        icons::describe_control(ui, &resp, label, Some(on), false);
        if resp.clicked() && !on {
            chosen = Some(*value);
        }
    }
    chosen
}

/// A labelled switch with a hint line under the label; returns the new state when tapped.
pub fn switch_row(ui: &mut Ui, label: &str, hint: &str, on: bool, id: &str) -> Option<bool> {
    let p = Palette::get();
    let width = ui.available_width();
    let text_w = width - 52.0 - 24.0;
    let title = ui.painter().layout(label.to_owned(), FontId::proportional(tokens::BODY), p.text, text_w);
    let sub = ui.painter().layout(hint.to_owned(), FontId::proportional(13.0), p.text_dim, text_w);
    let height = (title.size().y + sub.size().y + 20.0).max(64.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, tokens::RADIUS, p.card_hover);
    }
    let top = rect.center().y - (title.size().y + sub.size().y + 2.0) * 0.5;
    let sub_y = top + title.size().y + 2.0;
    ui.painter().galley(pos2(rect.left() + 4.0, top), title, p.text);
    ui.painter().galley(pos2(rect.left() + 4.0, sub_y), sub, p.text_dim);
    paint_switch(ui, Rect::from_center_size(pos2(rect.right() - 30.0, rect.center().y), vec2(52.0, 32.0)), on);
    icons::describe_control(ui, &resp, label, Some(on), false);
    resp.clicked().then_some(!on)
}

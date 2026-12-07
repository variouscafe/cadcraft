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

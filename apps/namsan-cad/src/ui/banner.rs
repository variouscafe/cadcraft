//! The warning banner under the top bar of the viewer ("some elements may not be displayed").

use egui::{Align2, FontId, Order, Rect, Ui, pos2, vec2};

use super::tokens;
use super::{Frame, UiState};
use crate::insets::Insets;
use crate::strings::{Key, text};

/// Where the banner sits (under the top bar), for the screen `screen` and the insets `i`.
pub fn rect(screen: Rect, i: Insets) -> Rect {
    let top = screen.top() + i.top + tokens::TOP_BAR;
    Rect::from_min_size(pos2(screen.left() + i.left, top), vec2(screen.width() - i.left - i.right, tokens::MIN_TOUCH))
}

/// Draw the banner when one is set; the close button clears it.
pub fn show(ui: &mut Ui, state: &mut UiState, frame: Frame) {
    if !state.partial_read {
        return;
    }
    let ctx = ui.ctx().clone();
    let screen = ctx.content_rect();
    let at = rect(screen, frame.insets);
    let mut dismissed = false;
    egui::Area::new(ui.scope_id().with("ns_banner")).order(Order::Foreground).fixed_pos(at.min).show(&ctx, |ui| {
        let (rect, _) = ui.allocate_exact_size(at.size(), egui::Sense::hover());
        ui.painter().rect_filled(rect, 0.0, tokens::WARN);
        let close = Rect::from_min_size(pos2(rect.right() - tokens::MIN_TOUCH, rect.top()), vec2(tokens::MIN_TOUCH, tokens::MIN_TOUCH));
        let font = FontId::proportional(14.0);
        let clip = Rect::from_min_max(rect.min, pos2(close.left(), rect.bottom()));
        ui.painter().with_clip_rect(clip).text(pos2(rect.left() + tokens::GUTTER, rect.center().y), Align2::LEFT_CENTER, text(frame.lang, Key::PartialRead), font, egui::Color32::WHITE);
        let resp = ui.interact(close, ui.scope_id().with("banner_close"), egui::Sense::click());
        let stroke = egui::Stroke::new(2.0, egui::Color32::WHITE);
        let c = close.center();
        ui.painter().line_segment([c + vec2(-7.0, -7.0), c + vec2(7.0, 7.0)], stroke);
        ui.painter().line_segment([c + vec2(-7.0, 7.0), c + vec2(7.0, -7.0)], stroke);
        cadcraft_ui_egui::icons::describe_control(ui, &resp, text(frame.lang, Key::Close), None, false);
        dismissed = resp.clicked();
    });
    if dismissed {
        state.partial_read = false;
    }
}

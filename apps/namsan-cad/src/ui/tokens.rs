//! Design tokens of the mobile UI. Sizes are in egui points, which equal dp on Android (eframe
//! uses the device density as `pixels_per_point`). Colours come from the engine's theme tokens
//! so the dark and light themes both apply.

use cadcraft_ui_egui::theme::Tokens;
use egui::Color32;

/// Smallest touch target edge (Material and Play guidance: 48dp).
pub const MIN_TOUCH: f32 = 48.0;
/// Height of the top bar below the status bar.
pub const TOP_BAR: f32 = 56.0;
/// Height of the bottom toolbar above the navigation bar.
pub const TOOLBAR: f32 = 64.0;
/// Outer margin of screens and bars.
pub const GUTTER: f32 = 16.0;
/// Body text size (sp).
pub const BODY: f32 = 16.0;
/// Bar titles.
pub const TITLE: f32 = 18.0;
/// Toolbar labels and captions.
pub const CAPTION: f32 = 12.0;
/// Toolbar and top-bar icon edge.
pub const ICON: f32 = 24.0;
/// Corner radius of buttons.
pub const RADIUS: u8 = 12;

/// Warning banner fill (white text on it has more than 4.5:1 contrast).
pub const WARN: Color32 = Color32::from_rgb(0x8F, 0x56, 0x00);
/// Destructive button fill (white text on it has more than 4.5:1 contrast).
pub const DANGER: Color32 = Color32::from_rgb(0xB0, 0x2A, 0x2A);

/// The colours the mobile screens use, resolved from the active theme.
#[derive(Clone, Copy)]
pub struct Palette {
    pub bar: Color32,
    pub bar_border: Color32,
    pub screen: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub card: Color32,
    pub card_hover: Color32,
    pub toast: Color32,
    pub on_toast: Color32,
}

impl Palette {
    pub fn get() -> Self {
        let t = Tokens::get();
        Self {
            bar: t.chrome,
            bar_border: t.border,
            screen: t.panel,
            text: t.text,
            text_dim: t.text_dim,
            accent: t.accent,
            on_accent: Color32::WHITE,
            card: t.control,
            card_hover: t.control_hover,
            toast: t.text,
            on_toast: t.chrome,
        }
    }
}

//! Tiny immediate-mode UI helpers (buttons and text). Only ASCII text: the built-in font has no accents.

use macroquad::prelude::*;

pub const BG: Color = Color::new(0.059, 0.075, 0.067, 1.0);
pub const FIELD_BG: Color = Color::new(0.09, 0.114, 0.102, 1.0);
pub const PANEL: Color = Color::new(0.122, 0.153, 0.137, 1.0);
pub const PANEL_HOVER: Color = Color::new(0.17, 0.21, 0.19, 1.0);
pub const BORDER: Color = Color::new(0.173, 0.22, 0.196, 1.0);
pub const ACCENT: Color = Color::new(0.365, 0.541, 0.235, 1.0);
pub const TEXT: Color = Color::new(0.933, 0.949, 0.937, 1.0);
pub const MUTED: Color = Color::new(0.604, 0.659, 0.627, 1.0);
pub const TARGET: Color = Color::new(0.30, 0.80, 0.95, 1.0);
pub const CENTER_TARGET: Color = Color::new(0.95, 0.80, 0.30, 1.0);

pub fn text_centered(text: &str, center_x: f32, baseline: f32, size: f32, color: Color) {
    let dims = measure_text(text, None, size as u16, 1.0);
    draw_text(text, center_x - dims.width / 2.0, baseline, size, color);
}

pub fn label(text: &str, x: f32, baseline: f32) {
    draw_text(text, x, baseline, 26.0, MUTED);
}

/// Draws a button and returns true in the frame it is clicked.
pub fn button(rect: Rect, text: &str, selected: bool) -> bool {
    let (mx, my) = mouse_position();
    let hovered = rect.contains(vec2(mx, my));
    let background = if selected {
        ACCENT
    } else if hovered {
        PANEL_HOVER
    } else {
        PANEL
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, background);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, BORDER);
    text_centered(text, rect.x + rect.w / 2.0, rect.y + rect.h / 2.0 + 9.0, 28.0, TEXT);
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

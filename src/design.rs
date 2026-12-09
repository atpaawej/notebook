//! Native visual primitives for Notebook's dark desktop interface.
use eframe::egui::{self, Color32, Stroke};

pub const CANVAS: Color32 = Color32::from_rgb(20, 20, 22);
pub const SIDEBAR: Color32 = Color32::from_rgb(11, 11, 13);
pub const MUTED: Color32 = Color32::from_gray(165);
pub const RAISED: Color32 = Color32::from_gray(34);
pub const HOVER: Color32 = Color32::from_gray(40);
pub const INK: Color32 = Color32::from_rgb(237, 237, 239);

pub fn install(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = CANVAS;
    visuals.window_fill = RAISED;
    visuals.extreme_bg_color = Color32::from_gray(27);
    visuals.override_text_color = Some(INK);
    visuals.selection.bg_fill = Color32::from_gray(65);
    visuals.selection.stroke = Stroke::new(1.0_f32, INK);
    visuals.widgets.noninteractive.bg_fill = SIDEBAR;
    visuals.widgets.noninteractive.fg_stroke.color = MUTED;
    visuals.widgets.inactive.bg_fill = RAISED;
    visuals.widgets.hovered.bg_fill = HOVER;
    visuals.widgets.active.bg_fill = Color32::from_gray(60);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
    ] {
        widget.corner_radius = 8.into();
        widget.bg_stroke = Stroke::NONE;
        widget.fg_stroke.color = INK;
    }
    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
        style.animation_time = 0.20;
    });
}

/// A full-width note row with a stable height and a single-line preview.
pub fn note_row(ui: &mut egui::Ui, title: &str, preview: &str, selected: bool) -> egui::Response {
    let title: String = title.chars().take(40).collect();
    let preview: String = preview.chars().take(54).collect();
    let text = egui::RichText::new(format!("{title}\n{preview}")).size(14.0);
    let fill = if selected {
        HOVER
    } else {
        Color32::TRANSPARENT
    };
    ui.add_sized(
        [ui.available_width(), 58.0],
        egui::Button::new(text).fill(fill).corner_radius(10),
    )
}

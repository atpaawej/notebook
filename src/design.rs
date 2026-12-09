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
    let title = title.lines().next().unwrap_or("Untitled");
    let preview = preview.lines().next().unwrap_or("").trim();
    let mut text = egui::text::LayoutJob::default();
    text.append(
        title,
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::proportional(14.0),
            color: INK,
            ..Default::default()
        },
    );
    if !preview.is_empty() {
        text.append(
            &format!("\n{preview}"),
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(12.0),
                color: MUTED,
                ..Default::default()
            },
        );
    }
    text.wrap.max_width = (ui.available_width() - 24.0).max(20.0);
    text.wrap.max_rows = if preview.is_empty() { 1 } else { 2 };
    text.wrap.break_anywhere = true;
    let height = if preview.is_empty() { 36.0 } else { 52.0 };
    let response = ui
        .scope(|ui| {
            ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            ui.visuals_mut().widgets.hovered.weak_bg_fill = HOVER;
            // A trailing zero-width shortcut reserves the leading alignment used
            // by egui for a button with secondary content.
            let mut button = egui::Button::new(text)
                .shortcut_text("\u{200b}")
                .corner_radius(6);
            if selected {
                button = button.fill(HOVER);
            }
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.add_sized([ui.available_width(), height], button)
            })
            .inner
        })
        .inner;
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.shrink(1.0),
            6,
            Stroke::new(1.0_f32, Color32::from_gray(155)),
            egui::StrokeKind::Inside,
        );
    }
    response.on_hover_text(title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_rows_make_room_for_preview_without_oversizing_empty_notes() {
        let ctx = egui::Context::default();
        install(&ctx);
        let mut heights = Vec::new();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                heights.push(note_row(ui, "Title", "", false).rect.height());
                heights.push(note_row(ui, "Title", "Preview", true).rect.height());
            });
        });
        assert_eq!(heights, [36.0, 52.0]);
    }

    #[test]
    fn note_titles_start_near_the_leading_edge() {
        let ctx = egui::Context::default();
        install(&ctx);
        let mut row_left = 0.0;
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                row_left = note_row(ui, "Design review", "", false).rect.left();
            });
        });
        let text_left = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text().contains("Design review") => {
                    Some(text.pos.x)
                }
                _ => None,
            })
            .expect("note title is drawn");
        assert!((0.0..=16.0).contains(&(text_left - row_left)));
    }
}

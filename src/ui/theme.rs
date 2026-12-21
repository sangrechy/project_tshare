use eframe::egui::{self, Color32, Rounding, Stroke, Visuals};

// Exact NetVision V3 Cyber-Terminal Palette
pub const BG: Color32 = Color32::from_rgb(5, 10, 14); // #050a0e
pub const BG_PANEL: Color32 = Color32::from_rgb(7, 13, 18); // #070d12
pub const BG_CARD: Color32 = Color32::from_rgb(11, 24, 32); // #0b1820
pub const BG_CARD_SELECTED: Color32 = Color32::from_rgb(14, 42, 24); // #0e2a18
pub const BORDER: Color32 = Color32::from_rgb(13, 34, 24); // #0d2218
pub const GREEN: Color32 = Color32::from_rgb(0, 255, 136); // #00ff88
pub const GREEN_DIM: Color32 = Color32::from_rgb(0, 204, 102); // #00cc66
pub const TEXT: Color32 = Color32::from_rgb(160, 255, 184); // #a0ffb8
pub const TEXT_DIM: Color32 = Color32::from_rgb(61, 122, 82); // #3d7a52
pub const CYAN: Color32 = Color32::from_rgb(0, 229, 255); // #00e5ff
pub const AMBER: Color32 = Color32::from_rgb(255, 179, 0); // #ffb300
pub const RED: Color32 = Color32::from_rgb(255, 59, 92); // #ff3b5c

pub fn apply_netvision_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = BG_PANEL;
    visuals.extreme_bg_color = Color32::from_rgb(10, 21, 32);
    visuals.faint_bg_color = Color32::from_rgb(8, 18, 24);
    visuals.window_rounding = Rounding::same(3.0);
    visuals.window_stroke = Stroke::new(1.0_f32, GREEN_DIM);
    visuals.override_text_color = Some(TEXT);

    visuals.widgets.noninteractive.bg_fill = BG_PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.noninteractive.rounding = Rounding::same(2.0);

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(10, 21, 32);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, GREEN);
    visuals.widgets.inactive.rounding = Rounding::same(2.0);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(14, 32, 24);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, GREEN_DIM);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, GREEN);
    visuals.widgets.hovered.rounding = Rounding::same(2.0);

    visuals.widgets.active.bg_fill = BG_CARD_SELECTED;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, GREEN);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, GREEN);
    visuals.widgets.active.rounding = Rounding::same(2.0);

    visuals.selection.bg_fill = Color32::from_rgb(14, 48, 28);
    visuals.selection.stroke = Stroke::new(1.0_f32, GREEN);

    ctx.set_visuals(visuals);
}

pub fn format_bytes(b: u64) -> String {
    if b == 0 {
        return "0 B".to_string();
    }
    if b < 1024 {
        return format!("{} B", b);
    }
    if b < 1_048_576 {
        return format!("{:.1} KB", b as f64 / 1024.0);
    }
    if b < 1_073_741_824 {
        return format!("{:.2} MB", b as f64 / 1_048_576.0);
    }
    format!("{:.2} GB", b as f64 / 1_073_741_824.0)
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .rounding(Rounding::same(3.0))
        .inner_margin(egui::Margin::same(12.0))
}

pub fn badge(ui: &mut egui::Ui, label: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 24);
    let border = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 90);
    egui::Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .rounding(Rounding::same(2.0))
        .inner_margin(egui::Margin::symmetric(6.0, 2.0))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(label)
                    .monospace()
                    .strong()
                    .size(10.5)
                    .color(color),
            );
        });
}

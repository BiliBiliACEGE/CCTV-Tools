//! 深色 / 浅色主题与全局视觉参数（含字号缩放）。

use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::Dark => "深色",
            ThemeMode::Light => "浅色",
            ThemeMode::System => "跟随系统",
        }
    }
}

/// 基准字号（未缩放时 Body 的大小）。
pub const BASE_FONT_SIZE: f32 = 13.0;

/// 字号缩放的允许范围。
pub const FONT_SCALE_MIN: f32 = 0.85;
pub const FONT_SCALE_MAX: f32 = 1.60;

/// 应用主题。
///
/// egui 0.38 起同时维护「深色」「浅色」两套样式，并按系统偏好自动切换；
/// 只调用 `set_visuals` 只改当前那一套，系统偏好一变就被覆盖回去。
/// 所以这里两套都写，再用 `set_theme` 钉死要显示的那一套。
pub fn apply(ctx: &egui::Context, mode: ThemeMode) {
    let dark = egui::Visuals::dark();
    let light = egui::Visuals::light();

    ctx.set_visuals_of(egui::Theme::Dark, dark.clone());
    ctx.set_visuals_of(egui::Theme::Light, light.clone());

    match mode {
        ThemeMode::Dark => {
            ctx.set_visuals_of(egui::Theme::Dark, dark);
            ctx.set_theme(egui::Theme::Dark);
        }
        ThemeMode::Light => {
            ctx.set_visuals_of(egui::Theme::Light, light);
            ctx.set_theme(egui::Theme::Light);
        }
        ThemeMode::System => {
            // 跟随系统：不钉死，交给 egui 按系统偏好选
            ctx.set_theme(egui::ThemePreference::System);
        }
    }
}

/// 按缩放系数重设全部文本样式。
///
/// egui 默认 `Small` 只有 9，而 `Body` 13——两者差近一半，
/// 表格里表头/次要列用 Small、标题用 Body，看上去就像两种字体。
/// 这里把比例收紧（Small 约为 Body 的 0.88），并让用户整体缩放。
pub fn apply_font_scale(ctx: &egui::Context, scale: f32) {
    let scale = scale.clamp(FONT_SCALE_MIN, FONT_SCALE_MAX);
    let body = BASE_FONT_SIZE * scale;

    ctx.all_styles_mut(|style| {
        use egui::{FontFamily, FontId, TextStyle};
        use std::collections::BTreeMap;

        let mut styles: BTreeMap<TextStyle, FontId> = BTreeMap::new();
        // 层级：Small < Body = Button = Monospace < Heading
        styles.insert(TextStyle::Small, FontId::new(body * 0.88, FontFamily::Proportional));
        styles.insert(TextStyle::Body, FontId::new(body, FontFamily::Proportional));
        styles.insert(TextStyle::Button, FontId::new(body, FontFamily::Proportional));
        styles.insert(TextStyle::Heading, FontId::new(body * 1.38, FontFamily::Proportional));
        styles.insert(TextStyle::Monospace, FontId::new(body, FontFamily::Monospace));
        style.text_styles = styles;

        // 间距随字号等比例走，否则字大了控件还挤在一起
        style.spacing.item_spacing = egui::vec2(8.0 * scale, 4.0 * scale);
        style.spacing.button_padding = egui::vec2(8.0 * scale, 3.0 * scale);
    });
}

/// 当前 Body 字号，供各处计算行高用。
pub fn body_size(scale: f32) -> f32 {
    BASE_FONT_SIZE * scale.clamp(FONT_SCALE_MIN, FONT_SCALE_MAX)
}

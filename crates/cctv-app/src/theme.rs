//! 深色 / 浅色主题与全局视觉参数（含字号缩放）。

use eframe::egui;

/// 应用里选择主题的三种口径。
///
/// 这套枚举只是给界面用的标签层，**状态本身不放这里**：
/// 主题的唯一来源是 egui 的 `Options::theme_preference`，
/// 它由 eframe 随 egui memory 一起持久化到 `app.ron`。
/// `Config` 里不再有 theme 字段，避免两套状态打架。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 3] = [ThemeMode::Dark, ThemeMode::Light, ThemeMode::System];

    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::Dark => "深色",
            ThemeMode::Light => "浅色",
            ThemeMode::System => "跟随系统",
        }
    }

    pub fn to_preference(self) -> egui::ThemePreference {
        match self {
            ThemeMode::Dark => egui::ThemePreference::Dark,
            ThemeMode::Light => egui::ThemePreference::Light,
            ThemeMode::System => egui::ThemePreference::System,
        }
    }

    pub fn from_preference(pref: egui::ThemePreference) -> Self {
        match pref {
            egui::ThemePreference::Dark => ThemeMode::Dark,
            egui::ThemePreference::Light => ThemeMode::Light,
            egui::ThemePreference::System => ThemeMode::System,
        }
    }
}

/// 基准字号（未缩放时 Body 的大小）。
pub const BASE_FONT_SIZE: f32 = 13.0;

/// 字号缩放的允许范围。
pub const FONT_SCALE_MIN: f32 = 0.85;
pub const FONT_SCALE_MAX: f32 = 1.60;

/// 从 egui 读当前主题偏好（唯一来源）。
pub fn current_mode(ctx: &egui::Context) -> ThemeMode {
    ThemeMode::from_preference(ctx.options(|o| o.theme_preference))
}

/// 设置主题偏好（写进 egui，持久化交给 eframe）。
pub fn set_mode(ctx: &egui::Context, mode: ThemeMode) {
    ctx.set_theme(mode.to_preference());
}

/// 首次运行（还没有任何 egui 持久化状态）时，深色比 egui 默认的「跟随系统」更合适。
///
/// 只在 `app.ron` 不存在时调用；存在就别动，用户的选择优先。
pub fn apply_default_if_first_run(ctx: &egui::Context) {
    let first_run = eframe::storage_dir("央视工具箱")
        .map(|dir| !dir.join("app.ron").exists())
        .unwrap_or(true);
    if first_run {
        set_mode(ctx, ThemeMode::Dark);
    }
}

/// 应用主题外观（颜色）。
///
/// 只负责两套 visuals 的配色；具体显示哪一套由 `theme_preference` 决定，
/// 那个状态不在这里改。
pub fn apply(ctx: &egui::Context) {
    let dark = egui::Visuals::dark();
    let light = egui::Visuals::light();
    ctx.set_visuals_of(egui::Theme::Dark, dark);
    ctx.set_visuals_of(egui::Theme::Light, light);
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

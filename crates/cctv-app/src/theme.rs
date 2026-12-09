//! 深色 / 浅色主题与全局视觉参数。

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

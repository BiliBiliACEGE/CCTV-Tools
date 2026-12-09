//! 央视工具箱 —— egui 桌面应用入口。

mod app;
mod demo;
mod requests;
mod rows;
mod theme;
mod views;
mod widgets;

// service / state 由 lib.rs 提供，bin 与集成测试共用同一份实现
pub use cctv_app::{service, state};

use std::sync::Arc;

use eframe::egui;

/// 内嵌中文字体（Noto Sans SC 子集），否则 egui 默认字体不含 CJK，界面会显示方块。
const CJK_FONT: &[u8] = include_bytes!("../../../assets/fonts/NotoSansSC-Subset.ttf");

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "noto_sans_sc".to_owned(),
        Arc::new(egui::FontData::from_static(CJK_FONT)),
    );

    // 正文与等宽都优先用中文字体，保证中英文混排一致
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, "noto_sans_sc".to_owned());
    }

    ctx.set_fonts(fonts);
}

/// Windows 会把「自认为在后台」的进程降速，启动时显式关掉。
fn disable_power_throttling() {
    let _ = cctv_core::http::disable_power_throttling();
}

fn main() -> eframe::Result<()> {
    disable_power_throttling();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("央视工具箱")
            .with_inner_size([1320.0, 880.0])
            .with_min_inner_size([1040.0, 660.0])
            .with_decorations(false),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "央视工具箱",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            Ok(Box::new(app::App::new(cc)))
        }),
    )
}

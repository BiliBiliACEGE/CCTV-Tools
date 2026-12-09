//! 设置视图：主题、输出目录、并发数、高清浏览器、环境自检。

use eframe::egui;

use crate::app::App;
use crate::service;
use crate::state;
use crate::theme::ThemeMode;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    egui::Frame::group(ui.style())
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_width(560.0);

            ui.heading("外观");
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("主题");
                for mode in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::System] {
                    let mut selected = app.theme == mode;
                    if ui
                        .selectable_label(selected, mode.label())
                        .clicked()
                        && !selected
                    {
                        app.theme = mode;
                        app.config.theme = match mode {
                            ThemeMode::Dark => "dark".to_string(),
                            ThemeMode::Light => "light".to_string(),
                            ThemeMode::System => "system".to_string(),
                        };
                        crate::theme::apply(ui.ctx(), mode);
                        state::save_config(&app.config);
                    }
                    selected = app.theme == mode;
                    let _ = selected;
                }
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("字号");
                let mut scale = app.font_scale;
                let slider = ui.add(
                    egui::Slider::new(
                        &mut scale,
                        crate::theme::FONT_SCALE_MIN..=crate::theme::FONT_SCALE_MAX,
                    )
                    .step_by(0.05)
                    .fixed_decimals(2)
                    .suffix("×"),
                );
                if slider.changed() {
                    app.font_scale = scale;
                    app.config.font_scale = scale;
                    crate::theme::apply_font_scale(ui.ctx(), scale);
                }
                if slider.drag_stopped() || slider.lost_focus() {
                    state::save_config(&app.config);
                }
                if ui.button("重置").clicked() {
                    app.font_scale = 1.0;
                    app.config.font_scale = 1.0;
                    crate::theme::apply_font_scale(ui.ctx(), 1.0);
                    state::save_config(&app.config);
                }
                ui.label(
                    egui::RichText::new(format!(
                        "正文约 {:.0} px",
                        crate::theme::body_size(app.font_scale)
                    ))
                    .weak(),
                );
            });

            ui.add_space(8.0);
            ui.heading("下载");
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("输出目录");
                ui.add(
                    egui::TextEdit::singleline(&mut app.download.output_dir)
                        .desired_width(330.0),
                );
                if ui.button("选择…").clicked() {
                    if let Some(dir) = rfd::FileDialog::new()
                        .set_directory(&app.download.output_dir)
                        .pick_folder()
                    {
                        app.download.output_dir = dir.to_string_lossy().into_owned();
                        app.config.output_dir = app.download.output_dir.clone();
                        state::save_config(&app.config);
                    }
                }
            });

            ui.horizontal(|ui| {
                ui.label("并发数");
                ui.add(
                    egui::DragValue::new(&mut app.download.workers)
                        .range(1..=32)
                        .speed(1.0),
                );
                ui.label("高清通道只取前 N 秒（0 = 全部）");
                ui.add(
                    egui::DragValue::new(&mut app.download.hd_seconds)
                        .range(0.0..=600.0)
                        .speed(1.0)
                        .suffix(" 秒"),
                );
            });

            ui.add_space(8.0);
            ui.heading("高清通道");
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("解密用浏览器");
                egui::ScrollArea::horizontal()
                    .id_salt("hd-browser")
                    .max_width(300.0)
                    .show(ui, |ui| {
                        let text = if app.download.hd_browser.is_empty() {
                            "（自动探测）".to_string()
                        } else {
                            app.download.hd_browser.clone()
                        };
                        ui.label(egui::RichText::new(text).monospace());
                    });
                if ui.button("选择…").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("浏览器可执行文件", &["exe"])
                        .pick_file()
                    {
                        let picked = path.to_string_lossy().into_owned();
                        service::set_browser(&picked);
                        app.download.hd_browser = picked.clone();
                        app.config.hd_browser = picked;
                        state::save_config(&app.config);
                    }
                }
                if !app.download.hd_browser.is_empty() && ui.button("还原自动探测").clicked() {
                    service::set_browser("");
                    app.download.hd_browser.clear();
                    app.config.hd_browser.clear();
                    state::save_config(&app.config);
                }
            });

            ui.add_space(8.0);
            ui.heading("环境自检");
            ui.separator();
            let info = service::env_info(&app.state);
            ui.label(format!("ffmpeg：{}", or_auto(&info.ffmpeg)));
            ui.label(format!("ffplay：{}", or_auto(&info.ffplay)));
            ui.label(format!("浏览器：{}", or_auto(&info.browser)));
            ui.label(format!("版本：{}", info.version));
            ui.label(format!("默认输出目录：{}", info.default_output));
        });
}

fn or_auto(text: &str) -> String {
    if text.is_empty() {
        "（未找到）".to_string()
    } else {
        text.to_string()
    }
}

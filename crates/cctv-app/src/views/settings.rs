//! 设置视图：主题、字号、输出目录、并发数、高清浏览器、环境自检。
//!
//! 布局说明：窗口最大化后横向空间很富余，但设置项本身是「标签 + 控件」的窄条，
//! 全部塞进一列会在右边留出大片空白。这里改成左右两栏：
//! 左栏放需要手动调的那几项，右栏放只读的环境自检。

use eframe::egui;

use crate::app::App;
use crate::service;
use crate::state;
use crate::theme::ThemeMode;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let total_w = ui.available_width();
    // 两栏，单栏不低于 420，窗口窄时自动退化成单栏
    let two_col = total_w >= 860.0;
    let col_w = if two_col {
        ((total_w - 16.0) / 2.0).max(420.0)
    } else {
        total_w
    };

    if two_col {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(col_w);
                left_column(app, ui);
            });
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.set_width(col_w);
                right_column(app, ui);
            });
        });
    } else {
        left_column(app, ui);
        ui.add_space(10.0);
        right_column(app, ui);
    }
}

/// 左栏：外观、下载、高清通道。
fn left_column(app: &mut App, ui: &mut egui::Ui) {
    section(ui, "外观", |ui| {
        ui.horizontal(|ui| {
            ui.label("主题");
            // 主题状态只存在于 egui；这里读它、写它，不再同步 Config
            let current = crate::theme::current_mode(ui.ctx());
            for mode in ThemeMode::ALL {
                if ui.selectable_label(current == mode, mode.label()).clicked()
                    && current != mode
                {
                    crate::theme::set_mode(ui.ctx(), mode);
                }
            }
        });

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
    });

    section(ui, "下载", |ui| {
        ui.horizontal(|ui| {
            ui.label("输出目录");
            let w = (ui.available_width() - 90.0).max(160.0);
            ui.add(egui::TextEdit::singleline(&mut app.download.output_dir).desired_width(w));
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
            ui.add_space(8.0);
            ui.label("高清通道只取前 N 秒（0 = 全部）");
            ui.add(
                egui::DragValue::new(&mut app.download.hd_seconds)
                    .range(0.0..=600.0)
                    .speed(1.0)
                    .suffix(" 秒"),
            );
        });

        ui.horizontal(|ui| {
            let mut show = app.download.show_logs;
            if ui.checkbox(&mut show, "显示下载日志").changed() {
                app.download.show_logs = show;
                app.config.show_logs = show;
                state::save_config(&app.config);
            }
            ui.label(egui::RichText::new("关闭后下载条只保留进度与状态").weak());
        });
    });

    section(ui, "高清通道", |ui| {
        ui.horizontal(|ui| {
            ui.label("解密用浏览器");
            egui::ScrollArea::horizontal()
                .id_salt("hd-browser")
                .max_width((ui.available_width() - 200.0).max(140.0))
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
        ui.label(
            egui::RichText::new("高清通道需要浏览器配合解密，留空则自动探测 Edge / Chrome。")
                .weak(),
        );
    });
}

/// 右栏：环境自检（只读）。
fn right_column(app: &mut App, ui: &mut egui::Ui) {
    section(ui, "环境自检", |ui| {
        let info = service::env_info(&app.state);
        // 用两列表格展示，路径长也能对齐
        egui::Grid::new("env-grid")
            .num_columns(2)
            .spacing(egui::vec2(14.0, 6.0))
            .show(ui, |ui| {
                let row = |ui: &mut egui::Ui, label: &str, value: &str| {
                    ui.label(egui::RichText::new(label).weak());
                    ui.add(egui::Label::new(value).truncate());
                    ui.end_row();
                };
                row(ui, "ffmpeg", &or_auto(&info.ffmpeg));
                row(ui, "ffplay", &or_auto(&info.ffplay));
                row(ui, "浏览器", &or_auto(&info.browser));
                row(ui, "版本", &info.version);
                row(ui, "默认输出目录", &info.default_output);
            });

        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(
                "ffmpeg / ffplay 用于转封装与预览取帧；缺失时下载仍可进行，但只能保留 ts。",
            )
            .weak(),
        );
    });

    section(ui, "关于", |ui| {
        ui.label("央视工具箱 —— 用 Rust + egui 重写的桌面版。");
        ui.label(
            egui::RichText::new(
                "不再依赖 Tauri / WebView / Node 构建链，产物是单个原生 exe。",
            )
            .weak(),
        );
        ui.add_space(4.0);
        ui.hyperlink_to(
            "项目主页",
            "https://github.com/BiliBiliACE/CCTV-Tools",
        );
    });
}

/// 一组设置项：标题 + 分隔线 + 内容。
fn section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style())
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading(title);
            ui.separator();
            ui.add_space(2.0);
            add(ui);
        });
    ui.add_space(10.0);
}

fn or_auto(text: &str) -> String {
    if text.is_empty() {
        "（未找到）".to_string()
    } else {
        text.to_string()
    }
}

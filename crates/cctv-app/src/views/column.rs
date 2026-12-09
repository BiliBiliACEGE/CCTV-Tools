//! 栏目页视图：栏目名解析 + 全部往期 + 栏目大全。

use eframe::egui;

use crate::app::App;
use crate::requests;
use crate::widgets;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    // 栏目页有三行筛选，整体放进一个容器，避免散落在页面里
    let fill = ui.visuals().faint_bg_color;
    egui::Frame::default()
        .fill(fill)
        .inner_margin(egui::Margin::symmetric(10, 7))
        .corner_radius(6)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.add(
                    egui::TextEdit::singleline(&mut app.source.column_input)
                        .hint_text("栏目名 / 栏目页地址 / TOPC id")
                        .desired_width(320.0),
                );
                if ui.button("解析栏目").clicked() {
                    let input = app.source.column_input.trim().to_string();
                    if input.is_empty() {
                        app.source.resource_hint = "请输入栏目名或栏目页地址".to_string();
                    } else {
                        app.source.resource_loading = true;
                        let req = app.next_request();
                        requests::resolve_column(&app.event_tx, req, input);
                    }
                }
                if app.source.resource_loading {
                    ui.spinner();
                }
            });

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label("往期范围");
                let ranges = [
                    ("all", "全部往期"),
                    ("10", "最近 10 年"),
                    ("5", "最近 5 年"),
                    ("3", "最近 3 年"),
                    ("1", "最近 1 年"),
                ];
                let current = app.source.column_range.clone();
                let label = ranges
                    .iter()
                    .find(|(value, _)| *value == current)
                    .map(|(_, label)| *label)
                    .unwrap_or("全部往期");
                egui::ComboBox::from_id_salt("column-range")
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        for (value, label) in ranges {
                            ui.selectable_value(
                                &mut app.source.column_range,
                                value.to_string(),
                                label,
                            );
                        }
                    });
                ui.label(egui::RichText::new("范围越大拉取越久，页面上方会显示进度").weak());
            });

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label("分类");
                let categories = app.source.col_categories.clone();
                egui::ComboBox::from_id_salt("col-category")
                    .selected_text(&app.source.col_category)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut app.source.col_category,
                            "全部".to_string(),
                            "全部",
                        );
                        for option in &categories {
                            ui.selectable_value(
                                &mut app.source.col_category,
                                option.clone(),
                                option.as_str(),
                            );
                        }
                    });

                ui.label("频道");
                let channels = app.source.col_channels.clone();
                egui::ComboBox::from_id_salt("col-channel")
                    .selected_text(&app.source.col_channel)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut app.source.col_channel,
                            "全部".to_string(),
                            "全部",
                        );
                        for option in &channels {
                            ui.selectable_value(
                                &mut app.source.col_channel,
                                option.clone(),
                                option.as_str(),
                            );
                        }
                    });

                if ui.button("浏览栏目大全").clicked() {
                    let category = app.source.col_category.clone();
                    let channel = app.source.col_channel.clone();
                    app.source.resource_loading = true;
                    app.source.resources.clear();
                    let req = app.next_request();
                    requests::browse_columns(
                        &app.event_tx,
                        req,
                        if category == "全部" {
                            String::new()
                        } else {
                            category
                        },
                        if channel == "全部" {
                            String::new()
                        } else {
                            channel
                        },
                    );
                }
            });
        });

    ui.add_space(6.0);

    widgets::workspace(app, ui, "栏目 / 栏目大全", "往期");
    ui.add_space(6.0);
    widgets::download_bar(app, ui);
}

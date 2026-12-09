//! 片库浏览视图。

use eframe::egui;

use crate::app::App;
use crate::requests;
use crate::widgets;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    widgets::toolbar(ui, |ui| {
        ui.label("分类");
        let options = app.source.lib_category_options.clone();
        egui::ComboBox::from_id_salt("lib-category")
            .selected_text(&app.source.lib_category)
            .show_ui(ui, |ui| {
                for option in &options {
                    ui.selectable_value(
                        &mut app.source.lib_category,
                        option.clone(),
                        option.as_str(),
                    );
                }
            });

        ui.label("题材");
        ui.add(
            egui::TextEdit::singleline(&mut app.source.lib_sc)
                .desired_width(110.0)
                .hint_text("如 都市"),
        );

        ui.label("年份");
        ui.add(
            egui::TextEdit::singleline(&mut app.source.lib_year)
                .desired_width(80.0)
                .hint_text("如 2024"),
        );

        if ui.button("浏览").clicked() {
            app.source.resource_loading = true;
            app.source.resources.clear();
            let req = app.next_request();
            requests::list_albums(
                &app.event_tx,
                req,
                app.source.lib_category.clone(),
                app.source.lib_sc.trim().to_string(),
                app.source.lib_year.trim().to_string(),
                1,
            );
        }
        if app.source.resource_loading {
            ui.spinner();
        }
    });

    ui.add_space(6.0);
    widgets::workspace(app, ui, "片库专辑", "剧集");
    ui.add_space(6.0);
    widgets::download_bar(app, ui);
}

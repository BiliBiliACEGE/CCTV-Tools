//! 听音视图。

use eframe::egui;

use crate::app::App;
use crate::requests;
use crate::widgets;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    widgets::toolbar(ui, |ui| {
        ui.label("分区");
        let sections = app.source.ting_sections.clone();
        egui::ComboBox::from_id_salt("ting-section")
            .selected_text(&app.source.ting_section)
            .show_ui(ui, |ui| {
                for section in &sections {
                    ui.selectable_value(
                        &mut app.source.ting_section,
                        section.clone(),
                        section.as_str(),
                    );
                }
            });

        if ui.button("加载").clicked() {
            app.source.resource_loading = true;
            app.source.resources.clear();
            let req = app.next_request();
            requests::list_ting_items(&app.event_tx, req, app.source.ting_section.clone(), 1);
        }
        if app.source.resource_loading {
            ui.spinner();
        }
    });

    ui.add_space(6.0);
    widgets::workspace(app, ui, "听音节目", "音频");
    ui.add_space(6.0);
    widgets::download_bar(app, ui);
}

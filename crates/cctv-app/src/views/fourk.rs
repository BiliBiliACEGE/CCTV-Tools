//! 4K 专区视图。

use eframe::egui;

use crate::app::App;
use crate::requests;
use crate::widgets;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    widgets::toolbar(ui, |ui| {
        ui.label("4K 专区为明文蓝光 1080P，标准通道即可下载。");
        if ui.button("加载专辑").clicked() {
            app.source.resource_loading = true;
            app.source.resources.clear();
            let req = app.next_request();
            requests::list_4k_albums(&app.event_tx, req, 1);
        }
        if app.source.resource_loading {
            ui.spinner();
        }
    });

    ui.add_space(6.0);
    widgets::workspace(app, ui, "4K 专辑", "剧集");
    ui.add_space(6.0);
    widgets::download_bar(app, ui);
}

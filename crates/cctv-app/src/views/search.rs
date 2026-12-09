//! 关键词搜索视图。

use eframe::egui;

use crate::app::App;
use crate::requests;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    crate::widgets::toolbar(ui, |ui| {
        let keyword = &mut app.source.keyword;
        let response = ui.add(
            egui::TextEdit::singleline(keyword)
                .hint_text("输入关键词，如「新闻联播」「中国诗词大会」")
                .desired_width(340.0),
        );
        let submitted = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if ui.button("搜索").clicked() || submitted {
            let keyword = keyword.trim().to_string();
            if keyword.is_empty() {
                app.source.resource_hint = "请输入关键词".to_string();
            } else {
                app.source.resource_loading = true;
                app.source.resources.clear();
                let req = app.next_request();
                requests::search(&app.event_tx, req, keyword, 1);
            }
        }
        if app.source.resource_loading {
            ui.spinner();
        }
    });

    ui.add_space(6.0);
    crate::widgets::direct_link_bar(app, ui);
    ui.add_space(6.0);

    crate::widgets::workspace(app, ui, "搜索结果", "视频");
    ui.add_space(6.0);
    crate::widgets::download_bar(app, ui);
}

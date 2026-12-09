//! 预览弹窗：取帧预览 + 外部播放器。
//!
//! 按 ADR-004，egui 里不做窗口内实时播放：改为用 ffmpeg 抓帧显示画面，
//! 并可一键拉起 ffplay / mpv / PotPlayer / VLC 播放。

use base64::Engine;
use eframe::egui;

use crate::app::App;
use crate::requests;
use crate::service;

/// 预览弹窗的内部状态。
pub struct PreviewState {
    pub open: bool,
    pub guid: String,
    pub title: String,
    pub page_url: String,
    /// 已解析的预览目标
    pub target: Option<service::PreviewTarget>,
    /// 取帧的媒体地址
    pub media_url: String,
    /// 取帧时间点（秒）
    pub at: f64,
    /// 当前帧的纹理
    pub frame: Option<egui::TextureHandle>,
    pub loading: bool,
    pub error: Option<String>,
    pub players: Vec<service::PlayerInfo>,
    pub selected_player: String,
}

impl Default for PreviewState {
    fn default() -> Self {
        PreviewState {
            open: false,
            guid: String::new(),
            title: String::new(),
            page_url: String::new(),
            target: None,
            media_url: String::new(),
            at: 0.0,
            frame: None,
            loading: false,
            error: None,
            players: Vec::new(),
            selected_player: String::new(),
        }
    }
}

/// 打开预览。
pub fn open(app: &mut App, guid: &str, title: &str, page_url: &str) {
    app.preview.open = true;
    app.preview.guid = guid.to_string();
    app.preview.title = title.to_string();
    app.preview.page_url = page_url.to_string();
    app.preview.target = None;
    app.preview.frame = None;
    app.preview.error = None;
    app.preview.loading = true;
    app.preview.media_url.clear();

    if app.preview.players.is_empty() {
        app.preview.players = service::preview_players();
        if let Some(first) = app.preview.players.first() {
            app.preview.selected_player = first.path.clone();
        }
    }

    let req = app.next_request();
    requests::resolve_preview(&app.event_tx, req, guid.to_string(), page_url.to_string());
}

/// 抓一帧。
pub fn grab_frame(app: &mut App) {
    if app.preview.media_url.is_empty() {
        return;
    }
    app.preview.loading = true;
    let req = app.next_request();
    requests::grab_frame(
        &app.event_tx,
        req,
        app.preview.media_url.clone(),
        app.preview.guid.clone(),
        app.preview.at,
    );
}

/// 画预览窗口。
pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.preview.open {
        return;
    }

    let mut open = app.preview.open;
    let mut request_frame = false;
    let mut request_play = false;
    let mut request_save = false;

    egui::Window::new("预览")
        .open(&mut open)
        .default_width(720.0)
        .default_height(560.0)
        .show(ctx, |ui| {
            if let Some(error) = &app.preview.error {
                ui.label(egui::RichText::new(error).color(ui.visuals().error_fg_color));
            }
            if let Some(target) = &app.preview.target {
                ui.label(egui::RichText::new(&target.title).heading());
                ui.label(format!(
                    "时长 {} · 频道 {}",
                    if target.duration.is_empty() {
                        "—"
                    } else {
                        &target.duration
                    },
                    if target.channel.is_empty() {
                        "—"
                    } else {
                        &target.channel
                    }
                ));
                ui.label(egui::RichText::new(&target.summary).small().weak());
            }

            ui.separator();

            // 画面
            if let Some(texture) = &app.preview.frame {
                let available = ui.available_width();
                let size = texture.resolution_vec2();
                let scale = (available / size.x).min(1.0);
                ui.image((texture.id(), size * scale));
            } else if app.preview.loading {
                ui.spinner();
                ui.label("正在取帧…");
            } else {
                ui.label(egui::RichText::new("尚未取帧").weak());
            }

            ui.separator();

            // 时间点
            ui.horizontal(|ui| {
                ui.label("时间点");
                let mut at = app.preview.at;
                if ui
                    .add(
                        egui::Slider::new(&mut at, 0.0..=3600.0)
                            .suffix(" 秒")
                            .step_by(0.5),
                    )
                    .changed()
                {
                    app.preview.at = at;
                    request_frame = true;
                }
                if ui.button("取帧").clicked() {
                    request_frame = true;
                }
            });

            ui.separator();

            // 外部播放器
            ui.horizontal(|ui| {
                ui.label("播放器");
                let players = app.preview.players.clone();
                if players.is_empty() {
                    ui.label(egui::RichText::new("未找到可用播放器").weak());
                } else {
                    egui::ComboBox::from_id_salt("preview-player")
                        .selected_text(player_label(&app.preview.selected_player))
                        .show_ui(ui, |ui| {
                            for player in &players {
                                ui.selectable_value(
                                    &mut app.preview.selected_player,
                                    player.path.clone(),
                                    &player.name,
                                );
                            }
                        });
                }
                if ui.button("播放").clicked() {
                    request_play = true;
                }
                if ui.button("停止").clicked() {
                    service::preview_stop();
                }
                if ui.button("保存当前帧").clicked() {
                    request_save = true;
                }
                if !app.preview.page_url.is_empty() && ui.button("打开视频页").clicked() {
                    let _ = service::open_url(&app.preview.page_url);
                }
            });
        });

    app.preview.open = open;

    if request_frame {
        grab_frame(app);
    }
    if request_play {
        let url = app.preview.media_url.clone();
        let title = app.preview.title.clone();
        let player = app.preview.selected_player.clone();
        if !url.is_empty() {
            if let Err(exc) = service::preview_play(&url, &title, &player) {
                app.preview.error = Some(exc.to_string());
            }
        }
    }

    if request_save {
        save_frame(app);
    }
}

/// 把当前时间点的帧另存为 PNG。
///
/// 用系统文件对话框选路径；截图宽度 1280（与旧版一致）。
fn save_frame(app: &mut App) {
    if app.preview.media_url.is_empty() {
        return;
    }
    let default_name = format!(
        "{}.png",
        if app.preview.title.is_empty() {
            app.preview.guid.clone()
        } else {
            app.preview.title.clone()
        }
    );
    let Some(path) = rfd::FileDialog::new()
        .add_filter("PNG 图片", &["png"])
        .set_file_name(&default_name)
        .save_file()
    else {
        return;
    };

    let media_url = app.preview.media_url.clone();
    let at = app.preview.at;
    let out_path = path.to_string_lossy().into_owned();
    let req = app.next_request();
    requests::save_frame(&app.event_tx, req, media_url, at, out_path);
}

fn player_label(path: &str) -> String {
    if path.is_empty() {
        "（未选择）".to_string()
    } else {
        std::path::Path::new(path)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string())
    }
}

/// 解码 base64 data URL 为 PNG 字节。
pub fn decode_data_url(data_url: &str) -> Option<Vec<u8>> {
    let payload = data_url.split_once(',')?.1;
    base64::engine::general_purpose::STANDARD
        .decode(payload.trim())
        .ok()
}

/// 把帧数据 URL 转成纹理。
pub fn texture_from_data_url(
    ctx: &egui::Context,
    name: &str,
    data_url: &str,
) -> Option<egui::TextureHandle> {
    let bytes = decode_data_url(data_url)?;
    let image = egui_extras::image::load_image_bytes(&bytes).ok()?;
    Some(ctx.load_texture(name, image, egui::TextureOptions::default()))
}

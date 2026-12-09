//! 共享界面组件：双列表工作区、下载条、日志。
//!
//! 对应旧版的 `components/workspace/ResourceWorkspace.vue` 与 `stores/download.ts`。
//!
//! 所有后台结果都经事件通道回到 UI 线程，UI 组件本身不碰线程。

use eframe::egui;

use cctv_core::model::Episode;

use crate::app::App;
use crate::requests;
use crate::service;
use crate::state::{self, Channel, LogLevel, ResourceRow, RowPayload};

/// 左侧资源列表 + 右侧剧集列表。
pub fn workspace(app: &mut App, ui: &mut egui::Ui, left_title: &str, right_title: &str) {
    ui.horizontal_top(|ui| {
        // 两个 Frame 各有 8px 内边距（左右共 32px），中间还有 8px 间距，必须让出来
        let spacing = ui.spacing().item_spacing.x;
        let width = ((ui.available_width() - 32.0 - spacing - 4.0) / 2.0).max(200.0);

        // 注意：Frame::group 的子 ui 会继承外层的 horizontal 布局，
        // 必须用 ui.vertical 显式切回竖排，否则行会横向排布、表格错位。
        egui::Frame::group(ui.style())
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.set_width(width);
                ui.set_min_height(340.0);
                ui.vertical(|ui| resource_panel(app, ui, left_title));
            });

        egui::Frame::group(ui.style())
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.set_width(width);
                ui.set_min_height(340.0);
                ui.vertical(|ui| episode_panel(app, ui, right_title));
            });
    });
}

/// 左列表。
fn resource_panel(app: &mut App, ui: &mut egui::Ui, title: &str) {
    ui.horizontal(|ui| {
        ui.heading(title);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if app.source.resource_loading {
                ui.spinner();
            }
        });
    });
    ui.separator();

    if !app.source.resource_hint.is_empty() {
        ui.label(egui::RichText::new(&app.source.resource_hint).small().weak());
        ui.separator();
    }

    if app.source.resources.is_empty() {
        ui.label(egui::RichText::new("暂无数据").weak());
        return;
    }

    let rows = app.source.resources.clone();

    // 表头
    let head_fill = ui.visuals().widgets.noninteractive.bg_fill;
    egui::Frame::default()
        .fill(head_fill)
        .inner_margin(egui::vec2(8.0, 4.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("标题").strong().small());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("副标题 / 徽标").strong().small());
                });
            });
        });
    ui.separator();

    egui::ScrollArea::vertical()
        .id_salt("resource-scroll")
        .show(ui, |ui| {
            for (i, row) in rows.iter().enumerate() {
                let active = app.source.active_resource_key.as_deref() == Some(row.key.as_str());
                let fill = if active {
                    ui.visuals().selection.bg_fill
                } else if i % 2 == 1 {
                    ui.visuals().faint_bg_color
                } else {
                    egui::Color32::TRANSPARENT
                };

                let color = if row.disabled {
                    ui.visuals().weak_text_color()
                } else {
                    ui.visuals().text_color()
                };

                let inner = egui::Frame::default()
                    .fill(fill)
                    .inner_margin(egui::vec2(8.0, 6.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&row.title).color(color),
                                )
                                .truncate(),
                            );
                            if let Some(b) = &row.badge {
                                ui.label(
                                    egui::RichText::new(format!(" [{b}]"))
                                        .small()
                                        .color(ui.visuals().warn_fg_color),
                                );
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if !row.subtitle.is_empty() {
                                        ui.label(
                                            egui::RichText::new(&row.subtitle).small().weak(),
                                        );
                                    }
                                },
                            );
                        });
                    });
                let response = inner.response;
                let clicked = response.clicked();
                if response.hovered() && !active {
                    ui.painter().rect_stroke(
                        response.rect,
                        2.0,
                        egui::Stroke::new(1.0, ui.visuals().selection.stroke.color),
                        egui::StrokeKind::Inside,
                    );
                }
                // 行分隔线（浅色细线，接近 Naive UI 的表格分隔）
                if i + 1 < rows.len() {
                    let line_rect = egui::Rect::from_min_size(
                        egui::pos2(response.rect.left(), response.rect.bottom()),
                        egui::vec2(response.rect.width(), 1.0),
                    );
                    ui.painter().rect_filled(
                        line_rect,
                        0.0,
                        ui.visuals().widgets.noninteractive.bg_stroke.color,
                    );
                }
                response.on_hover_ui(|ui| {
                    ui.label(egui::RichText::new(&row.title).strong());
                    if !row.subtitle.is_empty() {
                        ui.label(egui::RichText::new(&row.subtitle).small().weak());
                    }
                    hover_detail(ui, &row.payload);
                });
                if clicked {
                    app.source.active_resource_key = Some(row.key.clone());
                    activate_resource(app, row);
                }
                ui.add_space(2.0);
            }
        });
}

/// 选中左列表条目时加载右列表。
pub fn activate_resource(app: &mut App, row: &ResourceRow) {
    let payload = row.payload.clone();
    app.source.episodes.clear();
    app.source.selected_episodes.clear();
    app.source.episode_title.clear();
    app.source.episode_hint.clear();
    app.source.qualities.clear();

    match payload {
        RowPayload::Album(album) => {
            app.source.episode_title = album.title.clone();
            app.source.episode_loading = true;
            if album.album_id.is_empty() {
                app.source.episode_loading = false;
                app.source.episode_hint = "该条目没有专辑 ID".to_string();
            } else {
                let req = app.next_request();
                requests::list_album_episodes(&app.event_tx, req, album.album_id);
            }
        }
        RowPayload::Column(column) => {
            app.source.episode_title = column.name.clone();
            app.source.episode_loading = true;
            if column.topic_id.is_empty() {
                app.source.episode_loading = false;
                app.source.episode_hint = "该栏目没有往期接口".to_string();
            } else {
                let req = app.next_request();
                requests::list_column_all(
                    app.state.clone(),
                    &app.event_tx,
                    req,
                    column.topic_id,
                );
            }
        }
        RowPayload::Search(_) => {
            // 搜索结果本身就是视频，没有右列表
            app.source.episode_hint = "搜索结果即为视频，可直接勾选下载".to_string();
        }
    }
}

/// 右列表（剧集 / 往期 / 音频）。
fn episode_panel(app: &mut App, ui: &mut egui::Ui, title: &str) {
    let heading = if app.source.episode_title.is_empty() {
        title.to_string()
    } else {
        app.source.episode_title.clone()
    };
    ui.horizontal(|ui| {
        ui.heading(heading);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if app.source.episode_loading {
                ui.spinner();
            }
        });
    });
    ui.separator();

    if !app.source.episode_hint.is_empty() {
        ui.label(egui::RichText::new(&app.source.episode_hint).small().weak());
    }

    // 栏目往期可按年份与关键词筛选
    let years = app.source.episode_years();
    if !years.is_empty() {
        ui.horizontal(|ui| {
            ui.label("年份");
            let current = app.source.episode_year.clone();
            egui::ComboBox::from_id_salt("episode-year")
                .selected_text(if current == "all" {
                    "全部".to_string()
                } else {
                    current.clone()
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.source.episode_year, "all".to_string(), "全部");
                    for year in &years {
                        ui.selectable_value(&mut app.source.episode_year, year.clone(), year);
                    }
                });
            ui.label("排序");
            let desc = app.source.episode_order_desc;
            if ui.selectable_label(desc, "新→旧").clicked() {
                app.source.episode_order_desc = true;
            }
            if ui.selectable_label(!desc, "旧→新").clicked() {
                app.source.episode_order_desc = false;
            }
        });
    }

    if app.source.episodes.is_empty() {
        ui.label(egui::RichText::new("暂无条目").weak());
        return;
    }

    // 克隆可见列表，避免与闭包里对 app.source 的可变借用冲突
    let visible: Vec<(usize, Episode)> = app
        .source
        .visible_episodes(true)
        .into_iter()
        .map(|(index, episode)| (index, episode.clone()))
        .collect();

    let row_h = 38.0;

    // 表头
    let head_fill = ui.visuals().widgets.noninteractive.bg_fill;
    egui::Frame::default()
        .fill(head_fill)
        .inner_margin(egui::vec2(8.0, 4.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(44.0, 18.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.label(egui::RichText::new("期数").strong().small());
                    },
                );
                ui.label(egui::RichText::new("标题 / 副信息").strong().small());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("操作").strong().small());
                });
            });
        });
    ui.separator();

    egui::ScrollArea::vertical()
        .id_salt("episode-scroll")
        .show(ui, |ui| {
            let avail = ui.available_width();
            // 列宽：勾选 24 / 期数 44 / 操作 60，其余给标题
            let title_w = (avail - 24.0 - 44.0 - 60.0 - 24.0).max(80.0);
            for (i, (index, episode)) in visible.iter().enumerate() {
                let index = *index;
                let checked = app.source.is_selected(index);
                let fill = if checked {
                    ui.visuals().selection.bg_fill
                } else if i % 2 == 1 {
                    ui.visuals().faint_bg_color
                } else {
                    egui::Color32::TRANSPARENT
                };

                let frame = egui::Frame::default()
                    .fill(fill)
                    .inner_margin(egui::vec2(8.0, 4.0));
                let inner = frame.show(ui, |ui| {
                    ui.set_min_height(row_h);
                    ui.horizontal(|ui| {
                        let mut new_checked = checked;
                        if ui.checkbox(&mut new_checked, "").changed() && new_checked != checked
                        {
                            app.source.toggle_selected(index);
                            if new_checked && !episode.guid.is_empty() {
                                app.source.probing = true;
                                let req = app.next_request();
                                requests::list_qualities(
                                    &app.event_tx,
                                    req,
                                    episode.guid.clone(),
                                );
                            }
                        }
                        let number = crate::rows::episode_number(episode, index);
                        ui.allocate_ui_with_layout(
                            egui::vec2(44.0, row_h - 8.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.label(egui::RichText::new(number).weak().monospace());
                            },
                        );

                        let title = if episode.title.is_empty() {
                            "（无标题）".to_string()
                        } else {
                            episode.title.clone()
                        };
                        let subtitle = [
                            episode.sc.clone(),
                            episode.length.clone(),
                            episode.date.clone(),
                        ]
                        .iter()
                        .filter(|s| !s.is_empty())
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" · ");
                        ui.allocate_ui_with_layout(
                            egui::vec2(title_w, row_h - 8.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.add(
                                    egui::Label::new(egui::RichText::new(&title)).truncate(),
                                );
                                if !subtitle.is_empty() {
                                    ui.label(egui::RichText::new(subtitle).small().weak());
                                }
                            },
                        );

                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if ui.small_button("预览").clicked() {
                                    crate::views::preview::open(
                                        app,
                                        &episode.guid,
                                        &episode.title,
                                        &episode.url,
                                    );
                                }
                            },
                        );
                    })
                    .inner
                });
                let response = inner.response;
                if response.hovered() && !checked {
                    ui.painter().rect_stroke(
                        response.rect,
                        2.0,
                        egui::Stroke::new(1.0, ui.visuals().selection.stroke.color),
                        egui::StrokeKind::Inside,
                    );
                }
                if response.clicked() {
                    app.source.toggle_selected(index);
                }
            }
        });
}

/// 下载条：通道 / 并发 / 输出目录 / 开始 / 取消 / 进度 / 日志。
pub fn download_bar(app: &mut App, ui: &mut egui::Ui) {
    egui::Frame::group(ui.style())
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("通道");
                for channel in Channel::ALL {
                    ui.selectable_value(&mut app.download.channel, channel, channel.label());
                }

                ui.separator();

                ui.label("并发");
                ui.add(
                    egui::DragValue::new(&mut app.download.workers)
                        .range(1..=32)
                        .speed(1.0),
                );

                ui.separator();

                ui.label("清晰度");
                quality_picker(app, ui);

                ui.separator();

                ui.label("输出目录");
                egui::ScrollArea::horizontal()
                    .id_salt("output-dir")
                    .max_width(300.0)
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(&app.download.output_dir).monospace());
                    });

                ui.separator();

                let busy = app.download.busy;
                let ready = !busy && !app.source.selected_episodes.is_empty();
                if ui
                    .add_enabled(
                        ready,
                        egui::Button::new("开始下载").min_size(egui::vec2(90.0, 0.0)),
                    )
                    .clicked()
                {
                    start_download(app);
                }
                if ui
                    .add_enabled(
                        busy,
                        egui::Button::new("取消").min_size(egui::vec2(60.0, 0.0)),
                    )
                    .clicked()
                {
                    service::cancel_task(&app.state);
                    app.download.logs.push(state::LogEntry {
                        level: LogLevel::Info,
                        message: "已请求取消任务".to_string(),
                    });
                }
            });

            ui.add_space(4.0);

            if !app.download.status.is_empty() {
                ui.label(egui::RichText::new(&app.download.status).small());
            }

            let percent = app.download.percent;
            if percent >= 0.0 {
                ui.add(egui::ProgressBar::new((percent / 100.0) as f32).desired_height(14.0));
            }

            egui::ScrollArea::vertical()
                .id_salt("log")
                .max_height(110.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for entry in &app.download.logs {
                        let color = match entry.level {
                            LogLevel::Ok => ui.visuals().hyperlink_color,
                            LogLevel::Error => ui.visuals().error_fg_color,
                            LogLevel::Info => ui.visuals().text_color(),
                        };
                        ui.label(egui::RichText::new(&entry.message).small().color(color));
                    }
                });
        });
}

/// 悬停详情：按载荷类型列出关键字段（对应旧版 `rows.ts` 的 hover 构造）。
fn hover_detail(ui: &mut egui::Ui, payload: &RowPayload) {
    let field = |ui: &mut egui::Ui, label: &str, value: &str| {
        if !value.is_empty() {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("{label}：")).small().weak());
                ui.label(egui::RichText::new(value).small());
            });
        }
    };

    match payload {
        RowPayload::Search(item) => {
            field(ui, "频道", &item.channel);
            field(ui, "时长", &item.duration);
            field(ui, "发布时间", &item.upload_time);
            field(ui, "videoId", &item.id);
            field(ui, "视频页", &item.url);
        }
        RowPayload::Album(album) => {
            field(ui, "分类", &album.fc);
            let year_area = [album.year.clone(), album.area.clone()]
                .iter()
                .filter(|s| !s.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join(" · ");
            field(ui, "年份 / 地区", &year_area);
            field(ui, "主题", &album.sc);
            if album.count > 0 {
                field(ui, "集数", &format!("{} 集", album.count));
            }
            field(ui, "主演", &album.actors);
            field(ui, "首集 guid", &album.first_guid);
            field(ui, "简介", &album.brief);
        }
        RowPayload::Column(column) => {
            if column.topic_id.is_empty() {
                field(ui, "往期 ID", "（该栏目没有往期接口）");
            } else {
                field(ui, "往期 ID", &column.topic_id);
            }
            field(ui, "频道", &column.channel);
            let category = [column.fc.clone(), column.sc.clone()]
                .iter()
                .filter(|s| !s.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join(" · ");
            field(ui, "分类", &category);
            field(ui, "栏目页", &column.site);
        }
    }
}

/// 直接链接框：粘贴视频页地址，解析成可下载条目。
pub fn direct_link_bar(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label("直接链接");
        ui.add(
            egui::TextEdit::singleline(&mut app.source.direct_link)
                .hint_text("粘贴央视视频页地址，如 https://tv.cctv.com/2024/.../VIDE....shtml")
                .desired_width(460.0),
        );
        if ui.button("解析链接").clicked() {
            let link = app.source.direct_link.trim().to_string();
            if link.is_empty() {
                app.set_toast_message("请先粘贴视频页地址");
            } else if !link.starts_with("http") {
                app.set_toast_message("地址必须以 http 开头");
            } else {
                // 视频页可能只给 guid，直接拉一个单条剧集进右列表
                let req = app.next_request();
                requests::resolve_link(&app.event_tx, req, link);
                app.source.episode_loading = true;
            }
        }
        // 栏目大全的关键词搜索（复用内置清单的模糊匹配）
        if app.view == crate::app::View::Column {
            ui.separator();
            ui.label("栏目名");
            ui.add(
                egui::TextEdit::singleline(&mut app.source.column_search)
                    .hint_text("模糊搜索内置栏目清单")
                    .desired_width(200.0),
            );
            if ui.button("搜索栏目").clicked() {
                let hits = service::search_columns(&app.source.column_search, Some(false));
                if hits.is_empty() {
                    app.set_toast_message("没有匹配的栏目");
                } else {
                    app.source.resources = crate::rows::column_rows(&hits);
                    app.source.resource_hint = format!("{} 个匹配栏目", hits.len());
                }
            }
        }
        if app.source.episode_loading {
            ui.spinner();
        }
    });
}

/// 清晰度选择：按当前通道列出可用档位。
///
/// 高清通道只显示加密档（标准通道下载加密流会花屏），其余显示明文档位；
/// 与旧版一致，enc/h5e 在界面上统一折叠为「高清通道」。
fn quality_picker(app: &mut App, ui: &mut egui::Ui) {
    let channel = app.download.channel;
    // 克隆清晰度列表，避免闭包里与 app.source 的可变借用冲突
    let qualities: Vec<(String, String)> = app
        .source
        .current_qualities(channel)
        .into_iter()
        .map(|quality| {
            let label = if quality.resolution().is_empty() {
                quality.label.clone()
            } else {
                format!("{} · {}", quality.label, quality.resolution())
            };
            (quality.br.to_string(), label)
        })
        .collect();

    if qualities.is_empty() {
        ui.label(egui::RichText::new("（未探测）").small().weak());
        return;
    }

    let selected = app.source.quality_br.clone();
    egui::ComboBox::from_id_salt("quality-br")
        .selected_text(if selected == "auto" {
            "自动（最高明文）".to_string()
        } else {
            selected.clone()
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut app.source.quality_br, "auto".to_string(), "自动（最高明文）");
            for (br, label) in &qualities {
                ui.selectable_value(&mut app.source.quality_br, br.clone(), label);
            }
        });
}

/// 发起一次下载。
pub fn start_download(app: &mut App) {
    let album_title = app.source.episode_title.clone();
    let items = state::to_download_items(&app.source, &album_title);
    if items.is_empty() {
        return;
    }
    if app.download.output_dir.trim().is_empty() {
        app.download.logs.push(state::LogEntry {
            level: LogLevel::Error,
            message: "请先选择输出目录".to_string(),
        });
        return;
    }

    // 高清通道与「自动」清晰度都不指定码率
    let br = if app.download.channel == Channel::Hd || app.source.quality_br == "auto" {
        None
    } else {
        app.source.quality_br.parse::<i64>().ok()
    };

    let request = service::DownloadRequest {
        items,
        output_dir: app.download.output_dir.trim().to_string(),
        br,
        channel: app.download.channel.as_str().to_string(),
        workers: Some(app.download.workers),
        make_mp4: Some(true),
        keep_ts: Some(false),
        hd_seconds: Some(app.download.hd_seconds),
    };

    app.download.busy = true;
    app.download.percent = 0.0;
    app.download.status = "正在启动…".to_string();
    app.download.logs.clear();

    if let Err(exc) = service::start_download(app.state.clone(), app.event_tx.clone(), request) {
        app.download.busy = false;
        app.download.logs.push(state::LogEntry {
            level: LogLevel::Error,
            message: exc.to_string(),
        });
    }
}

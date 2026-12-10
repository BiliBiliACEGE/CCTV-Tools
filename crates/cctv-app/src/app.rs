//! 应用外壳：侧栏导航 + 自绘标题栏 + 视图分发。

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use eframe::egui;

use crate::requests;
use crate::rows;
use crate::service::{self, AppEvent, AppState};
use crate::state::{self, Config, DownloadState, SourceState};
use crate::theme;
use crate::views;

/// 六个主要视图，对应原 Vue 版的 6 个路由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Search,
    Library,
    Column,
    Ting,
    Fourk,
    Settings,
}

impl View {
    pub const ALL: [View; 6] = [
        View::Search,
        View::Library,
        View::Column,
        View::Ting,
        View::Fourk,
        View::Settings,
    ];

    pub fn title(self) -> &'static str {
        match self {
            View::Search => "关键词搜索",
            View::Library => "片库浏览",
            View::Column => "栏目页",
            View::Ting => "听音",
            View::Fourk => "4K 专区",
            View::Settings => "设置",
        }
    }

    /// 启动参数 `--view=` 用的名字。
    pub fn from_name(name: &str) -> Option<View> {
        match name.trim().to_ascii_lowercase().as_str() {
            "search" | "keywords" => Some(View::Search),
            "library" | "lib" => Some(View::Library),
            "column" | "columns" => Some(View::Column),
            "ting" | "audio" => Some(View::Ting),
            "4k" | "fourk" => Some(View::Fourk),
            "settings" | "prefs" => Some(View::Settings),
            _ => None,
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            View::Search => "◎",
            View::Library => "▤",
            View::Column => "▦",
            View::Ting => "♪",
            View::Fourk => "▶",
            View::Settings => "≡",
        }
    }
}

pub struct App {
    pub view: View,
    /// 演示数据是否已注入（避免每帧重复注入）
    pub demo_injected: bool,
    /// --autodownload：等演示数据就绪后自动发起一次下载
    pub pending_autodownload: bool,
    /// 字号缩放系数（与 Config 同步）
    pub font_scale: f32,
    pub source: SourceState,
    pub download: DownloadState,
    pub config: Config,
    pub state: Arc<AppState>,
    pub event_tx: Sender<AppEvent>,
    pub preview: crate::views::preview::PreviewState,
    events: Receiver<AppEvent>,
    /// 上一帧是否有新事件（用于按需重绘）
    needs_repaint: bool,
    /// 当前视图最新一次请求的编号，用于丢弃过期响应
    latest_req: u64,
    /// 一次性提示（错误信息等）
    toast: Option<(String, bool)>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = state::load_config();
        // 主题的唯一来源是 egui 的 theme_preference（eframe 已从 app.ron 恢复）。
        // 只有首次运行（没有 app.ron）时才给一个深色默认值。
        theme::apply(&cc.egui_ctx);
        theme::apply_default_if_first_run(&cc.egui_ctx);
        let font_scale = config.font_scale;
        theme::apply_font_scale(&cc.egui_ctx, font_scale);

        let default_output = resolve_default_output();
        let state = Arc::new(AppState::new(default_output.clone()));

        let (event_tx, events) = channel();

        let source = SourceState::new();
        let mut download = DownloadState {
            output_dir: if config.output_dir.is_empty() {
                default_output
            } else {
                config.output_dir.clone()
            },
            workers: config.workers.max(1),
            hd_browser: config.hd_browser.clone(),
            show_logs: config.show_logs,
            ..Default::default()
        };
        download.channel = state::Channel::Standard;

        // 恢复自定义高清浏览器（须在环境自检之前，env 显示才会生效）
        if !config.hd_browser.trim().is_empty() {
            service::set_browser(config.hd_browser.trim());
        }

        let mut app = App {
            view: View::Search,
            source,
            download,
            config,
            state,
            events,
            event_tx,
            preview: crate::views::preview::PreviewState::default(),
            needs_repaint: false,
            latest_req: 0,
            toast: None,
            demo_injected: false,
            pending_autodownload: false,
            font_scale,
        };
        app.init_filters();
        app.log_startup();
        app
    }

    /// 启动时写一行环境摘要到日志区。
    /// 日志区空着只剩「暂无日志」，看起来像坏了；给一行真实信息更能说明它在工作。
    fn log_startup(&mut self) {
        let info = service::env_info(&self.state);
        let pick = |v: &str| {
            if v.is_empty() {
                "未找到".to_string()
            } else {
                v.to_string()
            }
        };
        self.push_log(
            state::LogLevel::Info,
            format!(
                "央视工具箱 {} 已就绪",
                if info.version.is_empty() {
                    env!("CARGO_PKG_VERSION")
                } else {
                    &info.version
                }
            ),
        );
        self.push_log(
            state::LogLevel::Info,
            format!(
                "ffmpeg: {}　ffplay: {}　浏览器: {}",
                pick(&info.ffmpeg),
                pick(&info.ffplay),
                pick(&info.browser)
            ),
        );
        self.push_log(
            state::LogLevel::Info,
            format!("输出目录: {}", self.download.output_dir),
        );
    }

    /// 切到指定视图（会清空上一个视图已加载的内容，与点击侧栏一致）。
    pub fn switch_to(&mut self, view: View) {
        if self.view == view {
            return;
        }
        self.view = view;
        self.source.clear_content();
    }

    /// 安排一次自动下载（`--autodownload`），在演示数据注入后触发。
    pub fn schedule_autodownload(&mut self) {
        self.pending_autodownload = true;
    }

    /// 按名字切换视图（启动参数用）；名字不认识就留在默认视图。
    pub fn set_view_by_name(&mut self, name: &str) {
        if let Some(view) = View::from_name(name) {
            self.switch_to(view);
        }
    }

    /// 初始化可选筛选项（片库分类 / 听音分区 / 栏目大全）。
    fn init_filters(&mut self) {
        self.source.lib_category_options = service::library_categories();
        self.source.ting_sections = service::ting_sections();
        let (categories, channels) = service::column_filters();
        self.source.col_categories = categories.into_iter().map(String::from).collect();
        self.source.col_channels = channels.into_iter().map(String::from).collect();
    }

    /// 收取后台事件并落到状态上。
    ///
    /// 异步请求的结果带一个自增的 `req` 号；只有等于 `latest_req` 的结果才会被采纳，
    /// 过期响应直接丢弃（避免旧请求覆盖新结果，对应旧版的 `probeToken`）。
    fn drain_events(&mut self, ui_ctx: &egui::Context) {
        while let Ok(event) = self.events.try_recv() {
            match event {
                service::AppEvent::Progress(progress) => {
                    self.download.status = format!(
                        "{}/{} · {} · {}",
                        progress.index, progress.total, progress.name, progress.message
                    );
                    if progress.percent >= 0.0 {
                        self.download.percent = progress.percent;
                    }
                    self.download.busy = true;
                    self.needs_repaint = true;
                }
                service::AppEvent::Log(log) => {
                    self.push_log(state::LogLevel::parse(&log.level), log.message);
                    self.needs_repaint = true;
                }
                service::AppEvent::Done(done) => {
                    self.download.busy = false;
                    self.download.percent = if done.total > 0 { 100.0 } else { 0.0 };
                    let summary = if done.cancelled {
                        format!("已取消（成功 {} / 失败 {}）", done.success, done.failed)
                    } else {
                        format!("完成：成功 {} 个，失败 {} 个", done.success, done.failed)
                    };
                    self.download.status = summary.clone();
                    self.push_log(
                        if done.failed > 0 {
                            state::LogLevel::Error
                        } else {
                            state::LogLevel::Ok
                        },
                        summary,
                    );
                    // 记下产物路径，便于用户直接定位
                    for path in &done.outputs {
                        self.push_log(state::LogLevel::Ok, format!("产物：{path}"));
                    }
                    self.needs_repaint = true;
                }
                service::AppEvent::ColumnProgress { done, total, text } => {
                    self.source.resource_hint = format!("{text}（{done}/{total}）");
                    if total > 0 {
                        self.download.percent = (done as f64 / total as f64) * 100.0;
                    }
                    self.needs_repaint = true;
                }
                service::AppEvent::SearchResult { req, result } => {
                    if req != self.latest_req {
                        continue;
                    }
                    self.source.resource_loading = false;
                    match result {
                        Ok(paged) => {
                            self.source.resources = rows::search_rows(&paged.list);
                            self.source.resource_hint = format!("共 {} 条", paged.total);
                            // 搜索结果本身就是视频，直接铺进右列表
                            self.source.episodes.clear();
                            self.source.selected_episodes.clear();
                            self.source.episode_title = "搜索结果".to_string();
                            self.source.episode_hint =
                                "搜索结果即为视频，可直接勾选下载".to_string();
                        }
                        Err(message) => {
                            self.source.resources.clear();
                            self.source.resource_hint = format!("搜索失败：{message}");
                        }
                    }
                }
                service::AppEvent::AlbumsResult { req, result } => {
                    if req != self.latest_req {
                        continue;
                    }
                    self.source.resource_loading = false;
                    match result {
                        Ok(paged) => {
                            self.source.resources = rows::album_rows(&paged.list);
                            self.source.resource_hint = format!("共 {} 部", paged.total);
                        }
                        Err(message) => {
                            self.source.resources.clear();
                            self.source.resource_hint = format!("加载失败：{message}");
                        }
                    }
                }
                service::AppEvent::EpisodesResult { req, result } => {
                    if req != self.latest_req {
                        continue;
                    }
                    self.source.episode_loading = false;
                    match result {
                        Ok(episodes) => {
                            self.source.episodes = episodes;
                            self.source.episode_hint = format!("{} 集", self.source.episodes.len());
                        }
                        Err(message) => {
                            self.source.episodes.clear();
                            self.source.episode_hint = format!("加载失败：{message}");
                        }
                    }
                }
                service::AppEvent::ColumnAllResult { req, result } => {
                    if req != self.latest_req {
                        continue;
                    }
                    self.source.episode_loading = false;
                    match result {
                        Ok(outcome) => {
                            self.source.episodes = outcome.list;
                            self.source.episode_hint =
                                format!("{} 期", self.source.episodes.len());
                            self.source.resource_hint = format!("共 {} 条往期", outcome.total);
                        }
                        Err(message) => {
                            self.source.episodes.clear();
                            self.source.episode_hint = format!("加载失败：{message}");
                        }
                    }
                }
                service::AppEvent::TingResult { req, result } => {
                    if req != self.latest_req {
                        continue;
                    }
                    self.source.resource_loading = false;
                    match result {
                        Ok(ting) => {
                            self.source.resources = rows::episode_rows(&ting.list);
                            self.source.resource_hint = format!("{} 个节目", ting.list.len());
                        }
                        Err(message) => {
                            self.source.resources.clear();
                            self.source.resource_hint = format!("加载失败：{message}");
                        }
                    }
                }
                service::AppEvent::QualitiesResult { req, result } => {
                    if req != self.latest_req {
                        continue;
                    }
                    self.source.probing = false;
                    match result {
                        Ok(qualities) => self.source.qualities = qualities,
                        Err(message) => {
                            self.source.qualities.clear();
                            self.push_log(
                                state::LogLevel::Error,
                                format!("获取清晰度失败：{message}"),
                            );
                        }
                    }
                }
                service::AppEvent::PreviewResolved { req, result } => {
                    if req != self.latest_req {
                        continue;
                    }
                    self.preview.loading = false;
                    match result {
                        Ok(target) => {
                            self.preview.media_url = target.media_url.clone();
                            self.preview.target = Some(target);
                            self.preview.error = None;
                        }
                        Err(message) => {
                            self.preview.error = Some(format!("预览解析失败：{message}"));
                        }
                    }
                }
                service::AppEvent::FrameGrabbed { req, result } => {
                    if req != self.latest_req {
                        continue;
                    }
                    self.preview.loading = false;
                    match result {
                        Ok(data_url) => {
                            let ctx = ui_ctx.clone();
                            if let Some(texture) =
                                crate::views::preview::texture_from_data_url(&ctx, "frame", &data_url)
                            {
                                self.preview.frame = Some(texture);
                                self.preview.error = None;
                            } else {
                                self.preview.error = Some("取帧图片解码失败".to_string());
                            }
                        }
                        Err(message) => {
                            self.preview.error = Some(format!("取帧失败：{message}"));
                        }
                    }
                }
                service::AppEvent::LinkResolved { req, result } => {
                    if req != self.latest_req {
                        continue;
                    }
                    self.source.episode_loading = false;
                    match result {
                        Ok(episode) => {
                            self.source.episode_title = "直接链接".to_string();
                            self.source.episode_hint = "已解析为 1 条视频".to_string();
                            self.source.selected_episodes = vec![0];
                            self.source.episodes = vec![episode];
                        }
                        Err(message) => {
                            self.set_toast(format!("解析失败：{message}"), true);
                        }
                    }
                }
                service::AppEvent::ColumnsResult { req, result } => {
                    if req != self.latest_req {
                        continue;
                    }
                    self.source.resource_loading = false;
                    match result {
                        Ok(paged) => {
                            self.source.resources = rows::column_rows(&paged.list);
                            self.source.resource_hint = format!("共 {} 个栏目", paged.total);
                        }
                        Err(message) => {
                            self.source.resources.clear();
                            self.source.resource_hint = format!("加载失败：{message}");
                        }
                    }
                }
                service::AppEvent::FrameSaved { req, result } => {
                    if req != self.latest_req {
                        continue;
                    }
                    match result {
                        Ok(path) => self.set_toast(format!("已保存：{path}"), false),
                        Err(message) => {
                            self.preview.error = Some(format!("保存失败：{message}"));
                        }
                    }
                }
                service::AppEvent::ColumnResolved { req, result } => {
                    if req != self.latest_req {
                        continue;
                    }
                    self.source.resource_loading = false;
                    match result {
                        Ok(resolved) => {
                            if !resolved.candidates.is_empty() {
                                self.source.resources = rows::column_rows(&resolved.candidates);
                                self.source.resource_hint = format!(
                                    "找到 {} 个同名栏目，请选择",
                                    resolved.candidates.len()
                                );
                            } else if resolved.column_id.is_empty() {
                                self.source.resource_hint = "没有找到可用栏目".to_string();
                            } else {
                                self.source.episode_title = resolved.title.clone();
                                if !resolved.site.is_empty() {
                                    self.source.episode_hint =
                                        format!("栏目页：{}", resolved.site);
                                }
                                self.source.episode_loading = true;
                                let req = self.next_request();
                                requests::list_column_all(
                                    self.state.clone(),
                                    &self.event_tx,
                                    req,
                                    resolved.column_id.clone(),
                                );
                            }
                        }
                        Err(message) => {
                            self.source.resources.clear();
                            self.source.resource_hint = format!("解析失败：{message}");
                        }
                    }
                }
            }
        }
    }

    /// 记一条日志，并保持只留最近 300 条（与旧版一致）。
    fn push_log(&mut self, level: state::LogLevel, message: String) {
        self.download.logs.push(state::LogEntry { level, message });
        if self.download.logs.len() > 300 {
            let excess = self.download.logs.len() - 300;
            self.download.logs.drain(0..excess);
        }
    }

    /// 分配下一个请求号。只有最新号的结果会被采纳。
    pub fn next_request(&mut self) -> u64 {
        self.latest_req += 1;
        self.latest_req
    }

    fn set_toast(&mut self, message: impl Into<String>, is_error: bool) {
        self.toast = Some((message.into(), is_error));
    }

    /// 以非错误的方式提示一句话。
    pub fn set_toast_message(&mut self, message: impl Into<String>) {
        self.set_toast(message, false);
    }

    /// 在窗口底部显示一次性提示。
    fn show_toast(&mut self, ui: &mut egui::Ui) {
        let Some((message, is_error)) = self.toast.take() else {
            return;
        };
        egui::Window::new("提示")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -40.0))
            .show(ui.ctx(), |ui| {
                let color = if is_error {
                    ui.visuals().error_fg_color
                } else {
                    ui.visuals().text_color()
                };
                ui.label(egui::RichText::new(&message).color(color));
                if ui.button("知道了").clicked() {
                    ui.close();
                }
            });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("nav")
            .resizable(false)
            .exact_size(150.0)
            .show(ui, |ui| {
                ui.add_space(10.0);
                ui.heading("央视工具箱");
                ui.separator();
                ui.add_space(4.0);
                for view in View::ALL {
                    let selected = self.view == view;
                    let label = format!("{}  {}", view.icon(), view.title());
                    if ui.selectable_label(selected, label).clicked() {
                        self.switch_view(view);
                    }
                }
            });
    }

    /// 切换模式：清空上一个模式已加载的列表与选择。
    fn switch_view(&mut self, next: View) {
        if self.view == next {
            return;
        }
        self.view = next;
        self.source.clear_content();
        self.download.status.clear();
    }

    /// 无边框窗口的自绘标题栏：拖动区 + 最小化 / 最大化 / 关闭。
    fn title_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("titlebar")
            .exact_size(36.0)
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("央视工具箱").strong());

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(6.0);
                        if ui.button("×").clicked() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        if ui.button("□").clicked() {
                            let maximized =
                                ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
                            ui.ctx()
                                .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                        }
                        if ui.button("−").clicked() {
                            ui.ctx()
                                .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                    });

                    // 空白区域用作窗口拖动区
                    let drag_rect = ui.available_rect_before_wrap();
                    let response = ui.interact(
                        drag_rect,
                        ui.scope_id().with("titlebar-drag"),
                        egui::Sense::click_and_drag(),
                    );
                    if response.drag_started() {
                        ui.ctx()
                            .send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if response.double_clicked() {
                        let maximized =
                            ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
                        ui.ctx()
                            .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                    }
                });
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // 先把后台事件并入状态
        self.drain_events(ui.ctx());
        if self.needs_repaint {
            self.needs_repaint = false;
            ui.ctx().request_repaint();
        }

        // 演示数据：只注入一次（feature demo-data 编译时启用）
        if !self.demo_injected {
            crate::demo::inject(self);
            self.demo_injected = true;
        }

        // --autodownload：等演示数据注入后再发起下载
        if self.pending_autodownload {
            self.pending_autodownload = false;
            crate::widgets::start_download(self);
        }

        self.title_bar(ui);
        self.sidebar(ui);

        // 下载条固定在底部：它原先跟在 workspace 后面，
        // 而 workspace 用 available_height 占满剩余高度，
        // 窗口最大化后下载条就被挤到可视区之外，用户找不到「开始下载」。
        if self.view != View::Settings {
            // 底部 Panel 默认按内容自适应；日志区的 ScrollArea 在这种约束下
            // 会被压到只剩十几像素（实测 avail_h=19）。显式给一个下限。
            let mut dock = egui::Panel::bottom("download-dock").frame(
                egui::Frame::default()
                    .fill(ui.visuals().panel_fill)
                    .inner_margin(egui::Margin::symmetric(10, 8)),
            );
            if self.download.show_logs {
                dock = dock.min_size(150.0);
            }
            dock.show(ui, |ui| {
                crate::widgets::download_bar(self, ui);
            });
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(6.0);
            ui.heading(self.view.title());
            ui.separator();
            ui.add_space(6.0);

            match self.view {
                View::Search => views::search::show(self, ui),
                View::Library => views::library::show(self, ui),
                View::Column => views::column::show(self, ui),
                View::Ting => views::ting::show(self, ui),
                View::Fourk => views::fourk::show(self, ui),
                View::Settings => views::settings::show(self, ui),
            }
        });

        self.show_toast(ui);

        // 预览是独立的顶层窗口，画在主面板之外
        crate::views::preview::show(self, ui.ctx());
    }


}

/// 默认输出目录：优先「下载」文件夹，其次是可执行文件同级的 downloads。
pub fn resolve_default_output() -> String {
    if let Some(home) = std::env::var_os("USERPROFILE") {
        let downloads = std::path::PathBuf::from(home).join("Downloads");
        if downloads.is_dir() {
            return downloads.to_string_lossy().into_owned();
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let target = dir.join("downloads");
            let _ = std::fs::create_dir_all(&target);
            return target.to_string_lossy().into_owned();
        }
    }
    let fallback = std::env::temp_dir().join("cctv_downloads");
    let _ = std::fs::create_dir_all(&fallback);
    fallback.to_string_lossy().into_owned()
}

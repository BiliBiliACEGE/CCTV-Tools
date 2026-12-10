//! 服务层：把 `cctv-core` 的能力包装成 UI 可直接调用的异步接口。
//!
//! 与旧版 `commands.rs` 的差别只有一处：进度与日志不再通过 Tauri 事件广播，
//! 而是发到 `AppEvent` 通道，由 UI 线程每帧收取（ADR-009）。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc::Sender, Arc, Mutex};

use cctv_core::cctv::{album, column, columns_dir, fourk, search, ting, video};
use cctv_core::error::{Error, Result};

/// 带字符串错误的应用层结果（避免与 cctv_core 的单参数 Result 混淆）。
pub type AppResult<T> = std::result::Result<T, String>;
use cctv_core::model::{Album, Column, Episode, Paged, Quality, SearchItem};
use cctv_core::preview as cctv_preview;
pub use cctv_core::preview::{PlayerInfo, PreviewTarget};
use cctv_core::{cdp, download, ffmpeg, hd};

/// 应用全局状态。
pub struct AppState {
    /// 当前长任务的取消开关
    pub cancel: Mutex<Option<Arc<AtomicBool>>>,
    pub default_output: String,
}

impl AppState {
    pub fn new(default_output: String) -> Self {
        AppState {
            cancel: Mutex::new(None),
            default_output,
        }
    }

    /// 开始一个新任务，并把上一个任务标记为取消。
    pub fn begin_task(&self) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        if let Ok(mut guard) = self.cancel.lock() {
            if let Some(previous) = guard.take() {
                previous.store(true, Ordering::SeqCst);
            }
            *guard = Some(Arc::clone(&flag));
        }
        flag
    }

    pub fn request_cancel(&self) {
        if let Ok(guard) = self.cancel.lock() {
            if let Some(flag) = guard.as_ref() {
                flag.store(true, Ordering::SeqCst);
            }
        }
    }
}

/// 从 UI 发往后台任务的事件。
#[derive(Debug, Clone)]
pub enum AppEvent {
    /// 某个长任务的进度（下载 / 栏目全量拉取）
    Progress(TaskProgress),
    /// 任务日志
    Log(TaskLog),
    /// 任务结束
    Done(TaskDone),
    /// 栏目全量拉取进度
    ColumnProgress { done: usize, total: usize, text: String },
    /// 搜索结果（`req` 用于丢弃过期响应）
    SearchResult {
        req: u64,
        result: AppResult<Paged<SearchItem>>,
    },
    /// 片库专辑
    AlbumsResult {
        req: u64,
        result: AppResult<Paged<Album>>,
    },
    /// 专辑剧集
    EpisodesResult {
        req: u64,
        result: AppResult<Vec<Episode>>,
    },
    /// 栏目全部往期
    ColumnAllResult {
        req: u64,
        result: AppResult<column::ColumnAllResult>,
    },
    /// 听音节目（guid 已补齐）
    TingResult {
        req: u64,
        result: AppResult<ting::TingResult>,
    },
    /// 清晰度列表
    QualitiesResult {
        req: u64,
        result: AppResult<Vec<Quality>>,
    },
    /// 直接链接解析结果
    LinkResolved {
        req: u64,
        result: AppResult<Episode>,
    },
    /// 栏目大全浏览结果
    ColumnsResult {
        req: u64,
        result: AppResult<Paged<Column>>,
    },
    /// 栏目解析结果
    ColumnResolved {
        req: u64,
        result: AppResult<ColumnResolved>,
    },
    /// 预览目标解析结果
    PreviewResolved {
        req: u64,
        result: AppResult<PreviewTarget>,
    },
    /// 当前帧已另存为文件（返回路径）
    FrameSaved {
        req: u64,
        result: AppResult<String>,
    },
    /// 取帧结果（PNG data URL）
    FrameGrabbed {
        req: u64,
        result: AppResult<String>,
    },
}

#[derive(Debug, Clone)]
pub struct TaskProgress {
    pub index: usize,
    pub total: usize,
    pub name: String,
    /// 完成百分比 0-100（不确定时为 -1）
    pub percent: f64,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct TaskLog {
    pub level: String,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct TaskDone {
    pub total: usize,
    pub success: usize,
    pub failed: usize,
    pub cancelled: bool,
    pub outputs: Vec<String>,
}

/// 栏目的解析结果。
#[derive(Debug, Clone, Default)]
pub struct ColumnResolved {
    pub column_id: String,
    pub title: String,
    pub site: String,
    /// 同名/模糊匹配到多个时给出候选，由 UI 让用户选
    pub candidates: Vec<Column>,
}

/// 下载条目。
#[derive(Debug, Clone, Default)]
pub struct DownloadItem {
    pub guid: String,
    pub title: String,
    pub album_title: String,
    pub page_url: String,
}

/// 一次批量下载的请求。
#[derive(Debug, Clone, Default)]
pub struct DownloadRequest {
    pub items: Vec<DownloadItem>,
    pub output_dir: String,
    /// 目标码率代号；留空表示自动选最高明文档
    pub br: Option<i64>,
    /// `standard` | `hd` | `audio`
    pub channel: String,
    pub workers: Option<usize>,
    pub make_mp4: Option<bool>,
    pub keep_ts: Option<bool>,
    /// 高清通道只取前 N 秒（0 = 全部）
    pub hd_seconds: Option<f64>,
}

/// 环境自检结果。
#[derive(Debug, Clone, Default)]
pub struct EnvInfo {
    pub ffmpeg: String,
    pub ffplay: String,
    pub browser: String,
    pub default_output: String,
    pub version: String,
}

// --------------------------------------------------------------------------- //
// 环境自检
// --------------------------------------------------------------------------- //

pub fn env_info(state: &AppState) -> EnvInfo {
    EnvInfo {
        ffmpeg: ffmpeg::find_ffmpeg().unwrap_or_default(),
        ffplay: ffmpeg::find_ffplay().unwrap_or_default(),
        browser: cdp::find_browser().unwrap_or_default(),
        default_output: state.default_output.clone(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

/// 设置用户自定义的高清浏览器路径（空串表示清除，回退自动探测）。
pub fn set_browser(path: &str) {
    cdp::set_custom_browser(path);
}

// --------------------------------------------------------------------------- //
// 搜索 / 片库 / 专辑
// --------------------------------------------------------------------------- //

pub async fn search_videos(
    keyword: &str,
    page: Option<i64>,
    page_size: Option<i64>,
) -> Result<Paged<SearchItem>> {
    search::search_videos(
        keyword,
        page.unwrap_or(1),
        page_size.unwrap_or(30),
        "relevance",
        0,
        "",
        "-1",
    )
    .await
}

pub async fn list_albums(
    fc: &str,
    sc: Option<String>,
    area: Option<String>,
    year: Option<String>,
    letter: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
) -> Result<Paged<Album>> {
    // `fc` 直接用中文分类名（接口不认 dsj / jlp 这类缩写）
    cctv_core::cctv::library::list_albums(
        fc,
        &sc.unwrap_or_default(),
        &area.unwrap_or_default(),
        &year.unwrap_or_default(),
        &letter.unwrap_or_default(),
        "",
        page.unwrap_or(1),
        page_size.unwrap_or(30),
    )
    .await
}

pub async fn list_album_episodes(album_id: &str, max_pages: Option<i64>) -> Result<Vec<Episode>> {
    album::list_album_main_episodes(album_id, max_pages.unwrap_or(6)).await
}

/// 片库可选分类（UI 下拉直接用这份，避免前后端各写一遍）。
pub fn library_categories() -> Vec<String> {
    cctv_core::cctv::LIBRARY_CATEGORIES
        .iter()
        .map(|name| (*name).to_string())
        .collect()
}

// --------------------------------------------------------------------------- //
// 栏目
// --------------------------------------------------------------------------- //

/// 把「栏目名 / 栏目页地址 / TOPC id」统一解析成可用的栏目。
pub async fn resolve_column(input: &str) -> Result<ColumnResolved> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(Error::cctv("请输入栏目名或栏目页地址"));
    }

    if trimmed.starts_with("http") {
        let page = column::parse_column_page(trimmed).await?;
        return Ok(ColumnResolved {
            column_id: page.column_id,
            title: page.title,
            site: trimmed.to_string(),
            candidates: Vec::new(),
        });
    }

    if trimmed.starts_with("TOPC") {
        let found = columns_dir::find_column_by_topic(trimmed);
        return Ok(ColumnResolved {
            column_id: trimmed.to_string(),
            title: found.map(|c| c.name).unwrap_or_default(),
            site: String::new(),
            candidates: Vec::new(),
        });
    }

    let hits = columns_dir::search_columns(trimmed, true);
    if hits.is_empty() {
        return Err(Error::cctv(format!(
            "未在内置栏目清单中找到「{trimmed}」，可改用栏目页地址，或从「栏目大全」里选"
        )));
    }
    if let Some(exact) = hits.iter().find(|column| column.name == trimmed) {
        return Ok(ColumnResolved {
            column_id: exact.topic_id.clone(),
            title: exact.name.clone(),
            site: exact.site.clone(),
            candidates: Vec::new(),
        });
    }
    let first = &hits[0];
    if hits.len() == 1 {
        return Ok(ColumnResolved {
            column_id: first.topic_id.clone(),
            title: first.name.clone(),
            site: first.site.clone(),
            candidates: Vec::new(),
        });
    }
    Ok(ColumnResolved {
        column_id: String::new(),
        title: String::new(),
        site: String::new(),
        candidates: hits,
    })
}

/// 拉取栏目全部往期（跨年分块），进度通过 `AppEvent::ColumnProgress` 推送。
pub async fn list_column_all(
    state: &AppState,
    tx: &Sender<AppEvent>,
    column_id: &str,
    since: Option<String>,
    until: Option<String>,
    workers: Option<usize>,
) -> Result<column::ColumnAllResult> {
    let tx = tx.clone();
    let progress: column::ProgressFn = Arc::new(move |done, total, text| {
        let _ = tx.send(AppEvent::ColumnProgress { done, total, text });
    });

    let cancel = state.begin_task();
    column::list_column_all_videos(
        column_id,
        &since.unwrap_or_default(),
        &until.unwrap_or_default(),
        workers.unwrap_or(6),
        Some(progress),
        Some(cancel),
    )
    .await
}

pub fn search_columns(keyword: &str, only_usable: Option<bool>) -> Vec<Column> {
    columns_dir::search_columns(keyword, only_usable.unwrap_or(false))
}

/// 栏目大全的筛选项：分类与频道。
pub fn column_filters() -> (Vec<&'static str>, Vec<&'static str>) {
    (
        columns_dir::COLUMN_CATEGORIES
            .iter()
            .map(|(name, _)| *name)
            .collect(),
        columns_dir::COLUMN_CHANNELS
            .iter()
            .map(|(name, _)| *name)
            .collect(),
    )
}

pub async fn browse_columns(
    category: Option<String>,
    channel: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
) -> Result<Paged<Column>> {
    columns_dir::browse_columns(
        &category.unwrap_or_default(),
        &channel.unwrap_or_default(),
        page.unwrap_or(1),
        page_size.unwrap_or(40),
    )
    .await
}

// --------------------------------------------------------------------------- //
// 4K 专区 / 听音
// --------------------------------------------------------------------------- //

pub async fn list_4k_albums(page: Option<i64>, page_size: Option<i64>) -> Result<Paged<Album>> {
    fourk::list_4k_albums(page.unwrap_or(1), page_size.unwrap_or(60)).await
}

pub async fn list_ting_items(
    section: &str,
    page: Option<i64>,
    page_size: Option<i64>,
) -> Result<ting::TingResult> {
    ting::list_ting_items(section, page.unwrap_or(1), page_size.unwrap_or(60)).await
}

/// 并发补齐听音条目的 guid（首页 / 热听榜是静态页，只有视频页 ID）。
pub async fn resolve_ting_guids(items: &mut Vec<Episode>) {
    let mut pending: Vec<Episode> = items
        .iter()
        .filter(|item| item.guid.is_empty())
        .cloned()
        .collect();
    if pending.is_empty() {
        return;
    }
    ting::resolve_guids(&mut pending, 8).await;
    for resolved in pending {
        if let Some(slot) = items
            .iter_mut()
            .find(|item| item.guid.is_empty() && item.video_id == resolved.video_id)
        {
            slot.guid = resolved.guid;
        }
    }
}

pub fn ting_sections() -> Vec<String> {
    ting::TING_SECTIONS
        .iter()
        .map(|(name, _)| (*name).to_string())
        .collect()
}

// --------------------------------------------------------------------------- //
// 清晰度 / 预览
// --------------------------------------------------------------------------- //

pub async fn list_qualities(guid: &str) -> Result<Vec<Quality>> {
    let info = video::get_video_info(guid).await?;
    video::list_qualities(info.into(), false).await
}

pub async fn preview_resolve(
    guid: &str,
    br: Option<i64>,
    audio: Option<bool>,
    page_url: &str,
) -> Result<PreviewTarget> {
    // 搜索结果、听音条目常常只有视频页地址，这里补一次 guid 解析
    let guid = if guid.trim().is_empty() {
        if page_url.trim().is_empty() {
            return Err(Error::cctv("缺少视频标识（guid 与视频页地址都为空）"));
        }
        video::resolve_guid(page_url).await?
    } else {
        guid.to_string()
    };
    cctv_preview::resolve(&guid, br, audio.unwrap_or(false), page_url).await
}

pub fn preview_players() -> Vec<PlayerInfo> {
    cctv_preview::list_players()
}

pub fn preview_play(url: &str, title: &str, player: &str) -> Result<u32> {
    cctv_preview::play(url, title, player)
}

pub fn preview_stop() {
    cctv_preview::stop_player();
}

pub async fn preview_frame(
    media_url: &str,
    guid: &str,
    at: f64,
    width: Option<u32>,
) -> Result<String> {
    cctv_preview::grab_frame_data_url(media_url, guid, at, width.unwrap_or(640)).await
}

pub async fn preview_save_frame(
    media_url: &str,
    at: f64,
    width: Option<u32>,
    out_path: &str,
) -> Result<String> {
    cctv_preview::save_frame(media_url, out_path, at, width.unwrap_or(1280)).await
}

pub fn open_url(url: &str) -> Result<()> {
    cctv_preview::open_in_browser(url)
}

// --------------------------------------------------------------------------- //
// 下载
// --------------------------------------------------------------------------- //

/// 启动一次下载任务。
///
/// 立即返回，进度通过 `AppEvent` 推送。
///
/// 内部自建 tokio runtime 并放到后台线程执行：调用方**不需要**身处 runtime 中。
/// （早先这里用的是裸 `tokio::spawn`，从 UI 线程直接调用会 panic：
/// "there is no reactor running"。现在与 `requests.rs` 的后台任务保持一致。）
pub fn start_download(
    state: Arc<AppState>,
    tx: Sender<AppEvent>,
    request: DownloadRequest,
) -> Result<()> {
    if request.items.is_empty() {
        return Err(Error::cctv("没有要下载的条目"));
    }
    if request.output_dir.trim().is_empty() {
        return Err(Error::cctv("请先选择输出目录"));
    }

    let cancel = state.begin_task();
    let workers = request.workers.unwrap_or(8);
    let make_mp4 = request.make_mp4.unwrap_or(true);
    let keep_ts = request.keep_ts.unwrap_or(false);

    std::thread::spawn(move || {
        let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
            Ok(runtime) => runtime,
            Err(exc) => {
                let _ = tx.send(AppEvent::Log(TaskLog {
                    level: "error".to_string(),
                    message: format!("下载线程启动失败：{exc}"),
                }));
                return;
            }
        };
        runtime.block_on(run_download_task(request, tx, cancel, workers, make_mp4, keep_ts));
    });

    Ok(())
}

/// 下载任务主体（在被 runtime 阻塞执行）。
async fn run_download_task(
    request: DownloadRequest,
    tx: Sender<AppEvent>,
    cancel: Arc<AtomicBool>,
    workers: usize,
    make_mp4: bool,
    keep_ts: bool,
) {
    let total = request.items.len();
        let mut success = 0usize;
        let mut failed = 0usize;
        let mut outputs: Vec<String> = Vec::new();
        let mut cancelled = false;

        for (index, item) in request.items.iter().enumerate() {
            if cancel.load(Ordering::SeqCst) {
                cancelled = true;
                break;
            }

            let name = if item.title.is_empty() {
                item.guid.clone()
            } else {
                item.title.clone()
            };
            let tx_log = tx.clone();
            let log = move |level: &str, message: String| {
                let _ = tx_log.send(AppEvent::Log(TaskLog {
                    level: level.to_string(),
                    message,
                }));
            };

            let _ = tx.send(AppEvent::Progress(TaskProgress {
                index: index + 1,
                total,
                name: name.clone(),
                percent: 0.0,
                message: "开始".to_string(),
            }));

            // 搜索结果 / 听音条目可能只有视频页地址，先补 guid
            let guid = if !item.guid.is_empty() {
                item.guid.clone()
            } else if item.page_url.starts_with("http") {
                match video::resolve_guid(&item.page_url).await {
                    Ok(resolved) => resolved,
                    Err(exc) => {
                        failed += 1;
                        log("error", format!("✘ {name}：无法解析视频标识（{exc}）"));
                        continue;
                    }
                }
            } else {
                String::new()
            };

            let result = match request.channel.as_str() {
                "hd" => {
                    run_hd_task(&tx, item, &request, index, total, &name, cancel.clone()).await
                }
                "audio" => {
                    let tx_progress = tx.clone();
                    let name_for_progress = name.clone();
                    let progress: download::ProgressFn = Arc::new(move |done, total_seg, text| {
                        let percent = if total_seg > 0 {
                            done as f64 / total_seg as f64 * 100.0
                        } else {
                            -1.0
                        };
                        let _ = tx_progress.send(AppEvent::Progress(TaskProgress {
                            index: index + 1,
                            total,
                            name: name_for_progress.clone(),
                            percent,
                            message: text,
                        }));
                    });
                    download::download_audio(
                        &guid,
                        &request.output_dir,
                        &item.title,
                        workers,
                        Some(progress),
                        Some(cancel.clone()),
                        keep_ts,
                    )
                    .await
                }
                _ => {
                    let tx_progress = tx.clone();
                    let name_for_progress = name.clone();
                    let progress: download::ProgressFn = Arc::new(move |done, total_seg, text| {
                        let percent = if total_seg > 0 {
                            done as f64 / total_seg as f64 * 100.0
                        } else {
                            -1.0
                        };
                        let _ = tx_progress.send(AppEvent::Progress(TaskProgress {
                            index: index + 1,
                            total,
                            name: name_for_progress.clone(),
                            percent,
                            message: text,
                        }));
                    });
                    let target_dir = if item.album_title.is_empty() {
                        request.output_dir.clone()
                    } else {
                        std::path::Path::new(&request.output_dir)
                            .join(cctv_core::util::sanitize_filename(&item.album_title, 120))
                            .to_string_lossy()
                            .into_owned()
                    };
                    download::download_video(
                        &guid,
                        &target_dir,
                        &item.title,
                        request.br,
                        workers,
                        Some(progress),
                        Some(cancel.clone()),
                        make_mp4,
                        keep_ts,
                    )
                    .await
                }
            };

            if result.success {
                success += 1;
                outputs.push(result.output_path.clone());
                log("ok", format!("✔ {name} → {}", result.output_path));
            } else if result.message.as_str() == "已取消" {
                cancelled = true;
                break;
            } else {
                failed += 1;
                log("error", format!("✘ {name}：{}", result.message));
            }

            let _ = tx.send(AppEvent::Progress(TaskProgress {
                index: index + 1,
                total,
                name: name.clone(),
                percent: 100.0,
                message: if result.success {
                    "完成".to_string()
                } else {
                    result.message.clone()
                },
            }));
        }

        let _ = tx.send(AppEvent::Done(TaskDone {
            total,
            success,
            failed,
            cancelled,
            outputs,
        }));
}

async fn run_hd_task(
    tx: &Sender<AppEvent>,
    item: &DownloadItem,
    request: &DownloadRequest,
    index: usize,
    total: usize,
    name: &str,
    cancel: Arc<AtomicBool>,
) -> download::DownloadResult {
    // 高清通道需要视频页地址
    let page_url = if !item.page_url.is_empty() {
        item.page_url.clone()
    } else {
        match video::page_url_for_guid(&item.guid).await {
            Ok(url) => url,
            Err(exc) => {
                return download::DownloadResult {
                    success: false,
                    message: format!("无法确定视频页地址：{exc}"),
                    ..Default::default()
                }
            }
        }
    };

    let target_dir = if item.album_title.is_empty() {
        std::path::PathBuf::from(&request.output_dir)
    } else {
        std::path::PathBuf::from(&request.output_dir)
            .join(cctv_core::util::sanitize_filename(&item.album_title, 120))
    };
    if let Err(exc) = tokio::fs::create_dir_all(&target_dir).await {
        return download::DownloadResult {
            success: false,
            message: format!("创建输出目录失败：{exc}"),
            ..Default::default()
        };
    }
    let file_name = if item.title.is_empty() {
        item.guid.clone()
    } else {
        item.title.clone()
    };
    let out_path = target_dir.join(format!(
        "{}.mp4",
        cctv_core::util::sanitize_filename(&file_name, 120)
    ));

    let tx_progress = tx.clone();
    let name_for_progress = name.to_string();
    let progress: hd::ProgressFn = Arc::new(move |state| {
        let percent = if state.target > 0.0 {
            (state.buf_end / state.target * 100.0).min(100.0)
        } else {
            -1.0
        };
        let _ = tx_progress.send(AppEvent::Progress(TaskProgress {
            index: index + 1,
            total,
            name: name_for_progress.clone(),
            percent,
            message: format!(
                "浏览器解密中 · {} · 已落盘 {} 段",
                state.resolution, state.saved
            ),
        }));
    });

    let seconds = request.hd_seconds.unwrap_or(0.0);
    match hd::download_hd(
        &page_url,
        &out_path.to_string_lossy(),
        seconds,
        Some(progress),
        Some(cancel),
    )
    .await
    {
        Ok(path) => download::DownloadResult {
            success: true,
            output_path: path,
            message: "高清 720P".to_string(),
            quality_label: "高清 720P".to_string(),
            ..Default::default()
        },
        Err(exc) => download::DownloadResult {
            success: false,
            message: exc.to_string(),
            ..Default::default()
        },
    }
}

/// 取消当前任务（下载 / 录制 / 栏目全量拉取）。
pub fn cancel_task(state: &AppState) {
    state.request_cancel();
}


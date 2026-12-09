//! 后台请求的调度：所有网络调用都跑在 tokio 运行时里，结果经事件通道回到 UI 线程。
//!
//! UI 线程绝不直接改状态——每个请求带一个由 UI 分配的 `req` 号，UI 只接受最新一次请求的
//! 结果，过期响应直接丢弃（对应旧版 `probeToken` 的做法）。

use std::sync::mpsc::Sender;


use crate::service::{self, AppEvent, AppState};

/// 在后台线程上跑一个异步任务，把结果送回事件通道。
fn spawn<R>(
    tx: Sender<AppEvent>,
    req: u64,
    make_event: impl FnOnce(u64, Result<R, String>) -> AppEvent + Send + 'static,
    work: impl FnOnce(tokio::runtime::Runtime) -> Result<R, String> + Send + 'static,
) where
    R: Send + 'static,
{
    std::thread::spawn(move || {
        let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
            Ok(runtime) => runtime,
            Err(exc) => {
                let _ = tx.send(AppEvent::Log(service::TaskLog {
                    level: "error".to_string(),
                    message: format!("后台线程启动失败：{exc}"),
                }));
                return;
            }
        };
        let result = work(runtime);
        let _ = tx.send(make_event(req, result));
    });
}

/// 关键词搜索。
pub fn search(tx: &Sender<AppEvent>, req: u64, keyword: String, page: i64) {
    let tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::SearchResult { req, result },
        move |runtime| {
            runtime
                .block_on(service::search_videos(&keyword, Some(page), Some(30)))
                .map_err(|e| e.to_string())
        },
    );
}

/// 片库专辑列表。
pub fn list_albums(
    tx: &Sender<AppEvent>,
    req: u64,
    fc: String,
    sc: String,
    year: String,
    page: i64,
) {
    let tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::AlbumsResult { req, result },
        move |runtime| {
            runtime
                .block_on(service::list_albums(
                    &fc,
                    Some(sc),
                    Some(String::new()),
                    Some(year),
                    Some(String::new()),
                    Some(page),
                    Some(30),
                ))
                .map_err(|e| e.to_string())
        },
    );
}

/// 4K 专区专辑。
pub fn list_4k_albums(tx: &Sender<AppEvent>, req: u64, page: i64) {
    let tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::AlbumsResult { req, result },
        move |runtime| {
            runtime
                .block_on(service::list_4k_albums(Some(page), Some(60)))
                .map_err(|e| e.to_string())
        },
    );
}

/// 专辑剧集列表。
pub fn list_album_episodes(tx: &Sender<AppEvent>, req: u64, album_id: String) {
    let tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::EpisodesResult { req, result },
        move |runtime| {
            runtime
                .block_on(service::list_album_episodes(&album_id, Some(6)))
                .map_err(|e| e.to_string())
        },
    );
}

/// 栏目全部往期。
pub fn list_column_all(state: std::sync::Arc<AppState>, tx: &Sender<AppEvent>, req: u64, column_id: String) {
    let tx = tx.clone();
    let progress_tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::ColumnAllResult { req, result },
        move |runtime| {
            runtime
                .block_on(service::list_column_all(
                    &state,
                    &progress_tx,
                    &column_id,
                    None,
                    None,
                    Some(6),
                ))
                .map_err(|e| e.to_string())
        },
    );
}

/// 听音节目。
pub fn list_ting_items(tx: &Sender<AppEvent>, req: u64, section: String, page: i64) {
    let tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::TingResult { req, result },
        move |runtime| {
            runtime.block_on(async move {
                let mut listing = service::list_ting_items(&section, Some(page), Some(60))
                    .await
                    .map_err(|e| e.to_string())?;
                // 首页 / 热听榜是静态页，只有视频页 ID，需要并发补齐 guid
                service::resolve_ting_guids(&mut listing.list).await;
                Ok(listing)
            })
        },
    );
}

/// 清晰度列表。
pub fn list_qualities(tx: &Sender<AppEvent>, req: u64, guid: String) {
    let tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::QualitiesResult { req, result },
        move |runtime| {
            runtime
                .block_on(service::list_qualities(&guid))
                .map_err(|e| e.to_string())
        },
    );
}

/// 解析预览目标。
pub fn resolve_preview(tx: &Sender<AppEvent>, req: u64, guid: String, page_url: String) {
    let tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::PreviewResolved { req, result },
        move |runtime| {
            runtime
                .block_on(service::preview_resolve(&guid, None, None, &page_url))
                .map_err(|e| e.to_string())
        },
    );
}

/// 抓一帧。
pub fn grab_frame(
    tx: &Sender<AppEvent>,
    req: u64,
    media_url: String,
    guid: String,
    at: f64,
) {
    let tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::FrameGrabbed { req, result },
        move |runtime| {
            runtime
                .block_on(service::preview_frame(&media_url, &guid, at, Some(640)))
                .map_err(|e| e.to_string())
        },
    );
}

/// 栏目大全浏览（按分类 / 频道筛选 + 分页）。
pub fn browse_columns(tx: &Sender<AppEvent>, req: u64, category: String, channel: String) {
    let tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::ColumnsResult { req, result },
        move |runtime| {
            runtime
                .block_on(service::browse_columns(
                    Some(category),
                    Some(channel),
                    Some(1),
                    Some(40),
                ))
                .map_err(|e| e.to_string())
        },
    );
}

/// 把当前帧另存为文件。
pub fn save_frame(
    tx: &Sender<AppEvent>,
    req: u64,
    media_url: String,
    at: f64,
    out_path: String,
) {
    let tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::FrameSaved { req, result },
        move |runtime| {
            runtime
                .block_on(service::preview_save_frame(
                    &media_url,
                    at,
                    Some(1280),
                    &out_path,
                ))
                .map_err(|e| e.to_string())
        },
    );
}

/// 解析一条视频页链接，得到可直接下载的条目。
///
/// 旧版里这步在 `start_download` 内部完成；这里提前做，好让用户先确认结果。
pub fn resolve_link(tx: &Sender<AppEvent>, req: u64, page_url: String) {
    let tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::LinkResolved { req, result },
        move |runtime| {
            runtime
                .block_on(async move {
                    let guid = cctv_core::cctv::video::resolve_guid(&page_url)
                        .await
                        .map_err(|e| e.to_string())?;
                    Ok(cctv_core::model::Episode {
                        guid,
                        url: page_url.clone(),
                        ..Default::default()
                    })
                })
        },
    );
}

/// 解析栏目。
pub fn resolve_column(tx: &Sender<AppEvent>, req: u64, input: String) {
    let tx = tx.clone();
    spawn(
        tx,
        req,
        |req, result| AppEvent::ColumnResolved { req, result },
        move |runtime| {
            runtime
                .block_on(service::resolve_column(&input))
                .map_err(|e| e.to_string())
        },
    );
}


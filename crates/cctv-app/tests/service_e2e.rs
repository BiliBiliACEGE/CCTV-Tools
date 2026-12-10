//! 应用服务层的联网集成测试：直接调 `start_download`，验证 GUI 用的那条链路。
//!
//! 这些测试需要联网，默认 `#[ignore]`，用 `cargo test -p cctv-app -- --ignored` 跑。
//! 之所以从库这一层测：GUI 的点击路径没法在无头环境里稳定驱动，
//! 而 `start_download` 才是真正干活的地方，测它才有意义。

use std::sync::mpsc::channel;
use std::sync::Arc;
use std::time::{Duration, Instant};

use cctv_app::service::{self, AppState, DownloadItem, DownloadRequest};
use cctv_app::state::Channel;

/// 等一个事件，带超时。
fn recv_timeout(
    rx: &std::sync::mpsc::Receiver<service::AppEvent>,
    limit: Duration,
) -> Option<service::AppEvent> {
    rx.recv_timeout(limit).ok()
}

/// 走 service 层的真实下载：验证请求组装 → 分片下载 → 产物落盘。
#[test]
#[ignore = "需要联网，且会真实写文件"]
fn service_download_writes_output_file() {
    let out_dir = std::env::temp_dir().join("cctv-service-test");
    let _ = std::fs::remove_dir_all(&out_dir);
    std::fs::create_dir_all(&out_dir).expect("临时目录应可创建");

    let state = Arc::new(AppState::new(out_dir.to_string_lossy().into_owned()));
    let (tx, rx) = channel();

    // 取一个真实 guid
    let guid = {
        let rt = tokio::runtime::Runtime::new().expect("运行时");
        rt.block_on(async {
            let paged = cctv_core::cctv::search::search_videos(
                "新闻联播", 1, 5, "relevance", 0, "", "-1",
            )
            .await
            .expect("搜索接口应可用");
            for item in &paged.list {
                if item.id.starts_with("GUID") {
                    return item.id.clone();
                }
                if item.url.starts_with("http") {
                    if let Ok(g) = cctv_core::cctv::video::resolve_guid(&item.url).await {
                        if !g.is_empty() {
                            return g;
                        }
                    }
                }
            }
            panic!("应能解析出 guid");
        })
    };
    println!("使用 guid = {guid}");

    let request = DownloadRequest {
        items: vec![DownloadItem {
            guid,
            title: "service-test".to_string(),
            album_title: String::new(),
            page_url: String::new(),
        }],
        output_dir: out_dir.to_string_lossy().into_owned(),
        br: Some(450), // 最小档位，省带宽
        channel: Channel::Standard.as_str().to_string(),
        workers: Some(4),
        make_mp4: Some(true),
        keep_ts: Some(false),
        hd_seconds: Some(0.0),
    };

    // start_download 内部自建 runtime 并放到后台线程，调用方无需进入运行时
    service::start_download(state, tx, request).expect("下载应能启动");

    // 收事件直到完成或超时
    let deadline = Instant::now() + Duration::from_secs(180);
    let mut saw_progress = false;
    let mut saw_log = false;
    let mut finished = false;
    let mut finished_ok = false;
    let mut last_percent = 0.0f64;
    // 进度必须从 0 起步，并且单调不减
    let mut first_percent: Option<f64> = None;
    let mut percent_regressed = false;

    while Instant::now() < deadline {
        let Some(event) = recv_timeout(&rx, Duration::from_secs(5)) else {
            continue;
        };
        match event {
            service::AppEvent::Progress(p) => {
                saw_progress = true;
                if p.percent >= 0.0 {
                    if first_percent.is_none() {
                        first_percent = Some(p.percent);
                    }
                    if p.percent + 0.01 < last_percent {
                        percent_regressed = true;
                    }
                    last_percent = p.percent;
                }
            }
            service::AppEvent::Log(l) => {
                saw_log = true;
                println!("[{}] {}", l.level, l.message);
            }
            service::AppEvent::Done(done) => {
                finished = true;
                finished_ok = done.success > 0;
                println!(
                    "完成 总数={} 成功={} 失败={} 取消={} 产物={:?}",
                    done.total, done.success, done.failed, done.cancelled, done.outputs
                );
                break;
            }
            _ => {}
        }
    }

    assert!(saw_progress, "应收到进度事件");
    assert!(saw_log, "应收到日志事件");
    assert!(finished, "应在超时前收到完成事件（最后进度 {last_percent:.0}%）");
    assert!(finished_ok, "下载应成功");
    assert_eq!(
        first_percent,
        Some(0.0),
        "第一个有效进度应从 0% 起步，实际 {first_percent:?}"
    );
    assert!(
        !percent_regressed,
        "进度不应回退（最后 {last_percent:.0}%）"
    );
    assert!(
        last_percent >= 99.0,
        "完成时进度应接近 100%，实际 {last_percent:.0}%"
    );

    // 产物应落在输出目录里
    let files: Vec<_> = std::fs::read_dir(&out_dir)
        .expect("目录应可读")
        .filter_map(|e| e.ok())
        .collect();
    assert!(!files.is_empty(), "输出目录里应有产物");
    let mut total = 0u64;
    for f in &files {
        let meta = f.metadata().expect("应能读元数据");
        println!("产物 {} {} 字节", f.file_name().to_string_lossy(), meta.len());
        total += meta.len();
    }
    assert!(total > 1024, "产物应有实际体积");

    let _ = std::fs::remove_dir_all(&out_dir);
}

/// 空条目应在启动阶段就被拒绝，而不是起一个空任务。
#[test]
fn service_rejects_empty_download() {
    let out_dir = std::env::temp_dir().join("cctv-service-empty");
    let state = Arc::new(AppState::new(out_dir.to_string_lossy().into_owned()));
    let (tx, _rx) = channel();

    let request = DownloadRequest {
        items: Vec::new(),
        output_dir: out_dir.to_string_lossy().into_owned(),
        br: None,
        channel: Channel::Standard.as_str().to_string(),
        workers: None,
        make_mp4: None,
        keep_ts: None,
        hd_seconds: None,
    };

    let rt = tokio::runtime::Runtime::new().expect("运行时");
    let _guard = rt.enter();
    let result = service::start_download(state, tx, request);
    assert!(result.is_err(), "空条目应返回错误");
    println!("空条目错误信息：{}", result.unwrap_err());
}

/// 取消标志应在启动后尽快生效。
#[test]
#[ignore = "需要联网"]
fn service_download_can_be_cancelled() {
    let out_dir = std::env::temp_dir().join("cctv-service-cancel");
    let _ = std::fs::remove_dir_all(&out_dir);
    std::fs::create_dir_all(&out_dir).expect("临时目录应可创建");

    let state = Arc::new(AppState::new(out_dir.to_string_lossy().into_owned()));
    let (tx, rx) = channel();

    let guid = {
        let rt = tokio::runtime::Runtime::new().expect("运行时");
        rt.block_on(async {
            let paged = cctv_core::cctv::search::search_videos(
                "新闻联播", 1, 5, "relevance", 0, "", "-1",
            )
            .await
            .expect("搜索接口应可用");
            // 首条不一定带 GUID，回退到从视频页解析
            for item in &paged.list {
                if item.id.starts_with("GUID") {
                    return item.id.clone();
                }
                if item.url.starts_with("http") {
                    if let Ok(g) = cctv_core::cctv::video::resolve_guid(&item.url).await {
                        if !g.is_empty() {
                            return g;
                        }
                    }
                }
            }
            panic!("应能解析出 guid")
        })
    };

    let request = DownloadRequest {
        items: vec![DownloadItem {
            guid,
            title: "cancel-test".to_string(),
            album_title: String::new(),
            page_url: String::new(),
        }],
        output_dir: out_dir.to_string_lossy().into_owned(),
        br: Some(450),
        channel: Channel::Standard.as_str().to_string(),
        workers: Some(2),
        make_mp4: Some(true),
        keep_ts: Some(false),
        hd_seconds: Some(0.0),
    };

    let state_handle = state.clone();
    let rt = tokio::runtime::Runtime::new().expect("运行时");
    let _guard = rt.enter();
    service::start_download(state, tx, request).expect("下载应能启动");
    drop(_guard);
    let _keep_alive = &rt;

    // 等第一条进度就取消
    let start = Instant::now();
    let mut cancelled_sent = false;
    while start.elapsed() < Duration::from_secs(30) {
        match recv_timeout(&rx, Duration::from_secs(3)) {
            Some(service::AppEvent::Progress(_)) => {
                state_handle.request_cancel();
                cancelled_sent = true;
                break;
            }
            Some(service::AppEvent::Done(_)) => break, // 已经完成，也算正常
            _ => {}
        }
    }
    assert!(cancelled_sent || start.elapsed() >= Duration::from_secs(30), "应看到进度或超时");

    // 取消后应能收到完成事件（可能标记为取消）
    let mut got_done = false;
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        match recv_timeout(&rx, Duration::from_secs(5)) {
            Some(service::AppEvent::Done(d)) => {
                println!(
                    "取消后完成事件 成功={} 失败={} 取消={}",
                    d.success, d.failed, d.cancelled
                );
                got_done = true;
                break;
            }
            Some(_) => {}
            None => break,
        }
    }
    assert!(got_done, "取消后应收到完成事件");

    let _ = std::fs::remove_dir_all(&out_dir);
}

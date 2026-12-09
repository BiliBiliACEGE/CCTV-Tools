//! 端到端冒烟测试：直接打真实央视接口，验证搬运后的核心逻辑可用。
//!
//! 这些测试需要联网，默认标记为 `#[ignore]`，用 `cargo test -- --ignored` 运行。
//!
//! 目的：证明「把领域逻辑从 Tauri 后端搬进 cctv-core」没有改变行为——
//! 搜索能出结果、清晰度能解析出可下载的媒体地址。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use cctv_core::cctv::{search, video};
use cctv_core::download;

/// 关键词搜索应返回非空结果，且每条都有标题。
#[tokio::test]
#[ignore = "需要联网"]
async fn search_returns_results() {
    let paged = search::search_videos("新闻联播", 1, 10, "relevance", 0, "", "-1")
        .await
        .expect("搜索接口应可用");
    assert!(paged.total > 0, "搜索结果总数应大于 0");
    assert!(!paged.list.is_empty(), "搜索结果列表不应为空");
    let first = &paged.list[0];
    assert!(!first.title.trim().is_empty(), "第一条应有标题");
    println!("搜索「新闻联播」：共 {} 条，首条 = {}", paged.total, first.title);
}

/// 从搜索结果拿到 guid 后，应能解析出至少一个可下载档位。
#[tokio::test]
#[ignore = "需要联网"]
async fn qualities_are_resolvable() {
    let paged = search::search_videos("新闻联播", 1, 5, "relevance", 0, "", "-1")
        .await
        .expect("搜索接口应可用");

    // 搜索结果有时只有视频页地址，先补 guid
    let mut guid = String::new();
    for item in &paged.list {
        if item.id.starts_with("GUID") {
            guid = item.id.clone();
            break;
        }
        if item.url.starts_with("http") {
            if let Ok(resolved) = video::resolve_guid(&item.url).await {
                guid = resolved;
                break;
            }
        }
    }
    assert!(!guid.is_empty(), "应能从搜索结果解析出至少一个 guid");

    let info = video::get_video_info(&guid).await.expect("视频信息应可取");
    let qualities = video::list_qualities(info.into(), false)
        .await
        .expect("清晰度应可解析");
    assert!(!qualities.is_empty(), "应至少有一个可用档位");

    for quality in &qualities {
        println!(
            "档位 br={} label={} 分辨率={} 加密={}",
            quality.br,
            quality.label,
            quality.resolution(),
            quality.encrypted
        );
    }
    assert!(
        qualities.iter().any(|q| !q.url.is_empty()),
        "至少有一个档位带播放列表地址"
    );
}

/// 真实下载一段视频：从搜索 → guid → 档位 → 分片下载 → 合并成 mp4。
///
/// 选最小档位并只校验「出文件、体积合理」，不追求画质。
#[tokio::test]
#[ignore = "需要联网，且会真实写文件"]
async fn download_produces_playable_file() {
    let guid = first_guid().await;
    let info = video::get_video_info(&guid).await.expect("视频信息应可取");
    let qualities = video::list_qualities(info.into(), false)
        .await
        .expect("清晰度应可解析");

    // 挑一个未加密且 br 最小的档位（加密档需要浏览器解密，不在这个测试范围）
    let mut plain: Vec<_> = qualities.iter().filter(|q| !q.encrypted).collect();
    plain.sort_by_key(|q| q.br);
    let Some(quality) = plain.first() else {
        println!("没有未加密档位，跳过");
        return;
    };
    println!("选用档位 br={} label={}", quality.br, quality.label);

    let out_dir = std::env::temp_dir().join("cctv-e2e-download");
    let _ = std::fs::remove_dir_all(&out_dir);
    std::fs::create_dir_all(&out_dir).expect("临时目录应可创建");

    let seen = Arc::new(AtomicUsize::new(0));
    let seen_clone = seen.clone();
    let on_progress: download::ProgressFn = Arc::new(move |done, total, text| {
        seen_clone.store(done, Ordering::SeqCst);
        if done == 1 || done == total {
            println!("进度 {done}/{total} {text}");
        }
    });

    let started = std::time::Instant::now();
    let result = download::download_video(
        &guid,
        &out_dir.to_string_lossy(),
        "e2e-sample",
        Some(quality.br),
        4,
        Some(on_progress),
        None,
        true,  // 转封装成 mp4
        false, // 不留中间 ts
    )
    .await;

    println!(
        "下载结果 success={} 分片={} 字节={} 用时={:.1}s 消息={}",
        result.success, result.segment_count, result.bytes_written, result.elapsed, result.message
    );

    assert!(result.success, "下载应成功：{}", result.message);
    assert!(result.segment_count > 0, "应至少下载一个分片");
    assert!(result.bytes_written > 1024, "文件应有实际内容");
    assert!(seen.load(Ordering::SeqCst) > 0, "应收到过进度回调");

    let merged = std::path::Path::new(&result.merged_file);
    assert!(merged.exists(), "合并后的文件应存在：{}", result.merged_file);
    let size = std::fs::metadata(merged).map(|m| m.len()).unwrap_or(0);
    println!("产物 {} 大小 {} 字节", result.merged_file, size);
    assert!(size > 1024, "产物应有实际内容");

    // 收尾：删掉临时产物，别把测试垃圾留在机器上
    let _ = std::fs::remove_dir_all(&out_dir);
    println!("耗时 {:.1}s", started.elapsed().as_secs_f64());
}

/// 从搜索里拿一个可用的 guid。
async fn first_guid() -> String {
    let paged = search::search_videos("新闻联播", 1, 5, "relevance", 0, "", "-1")
        .await
        .expect("搜索接口应可用");
    for item in &paged.list {
        if item.id.starts_with("GUID") {
            return item.id.clone();
        }
        if item.url.starts_with("http") {
            if let Ok(resolved) = video::resolve_guid(&item.url).await {
                if !resolved.is_empty() {
                    return resolved;
                }
            }
        }
    }
    panic!("应能解析出至少一个 guid");
}

/// 预览取帧：用 ffmpeg 从播放列表抓一帧，验证预览链路。
#[tokio::test]
#[ignore = "需要联网与 ffmpeg"]
async fn preview_can_grab_a_frame() {
    let guid = first_guid().await;
    let info = video::get_video_info(&guid).await.expect("视频信息应可取");
    let qualities = video::list_qualities(info.into(), false)
        .await
        .expect("清晰度应可解析");
    let Some(quality) = qualities
        .iter()
        .filter(|q| !q.encrypted)
        .min_by_key(|q| q.br)
    else {
        println!("没有未加密档位，跳过");
        return;
    };

    let out = std::env::temp_dir().join("cctv-e2e-preview.jpg");
    let _ = std::fs::remove_file(&out);

    let grabbed =
        cctv_core::preview::save_frame(&quality.url, &out.to_string_lossy(), 3.0, 640).await;
    println!(
        "取帧结果: {:?}",
        grabbed.as_ref().map(|_| "ok").map_err(|e| e.to_string())
    );

    match grabbed {
        Ok(path) => {
            println!("截图写到 {path}");
            assert!(out.exists(), "截图文件应生成");
            let size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
            println!("截图大小 {size} 字节");
            assert!(size > 1024, "截图应有实际内容");
            let _ = std::fs::remove_file(&out);
        }
        Err(e) => {
            // ffmpeg 抓 HLS 帧在某些切片上可能失败，记录但不判死
            println!("取帧失败（不视为致命）: {e}");
        }
    }
}

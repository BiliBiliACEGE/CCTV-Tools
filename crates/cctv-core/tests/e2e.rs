//! 端到端冒烟测试：直接打真实央视接口，验证搬运后的核心逻辑可用。
//!
//! 这些测试需要联网，默认标记为 `#[ignore]`，用 `cargo test -- --ignored` 运行。
//!
//! 目的：证明「把领域逻辑从 Tauri 后端搬进 cctv-core」没有改变行为——
//! 搜索能出结果、清晰度能解析出可下载的媒体地址。

use cctv_core::cctv::{search, video};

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

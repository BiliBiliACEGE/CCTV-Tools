//! 演示数据注入：在编译期用 `--features demo-data` 打开。
//! 打开后，搜索视图会在启动 800ms 后自动填入一批假数据，
//! 用于截图与 UI 调试，不影响真实请求。

use crate::app::App;

#[cfg(feature = "demo-data")]
use crate::rows;

#[cfg(feature = "demo-data")]
pub fn inject(app: &mut App) {
    let items: Vec<cctv_core::model::SearchItem> = (1..=12)
        .map(|i| cctv_core::model::SearchItem {
            id: format!("GUIDDEMO{i:04}"),
            title: format!("【演示】新闻联播 2026年12月{i:02}日 第{i}期"),
            url: format!("https://tv.cctv.com/2026/12/{i:02}/VIDEdemo{i}.shtml"),
            image: String::new(),
            duration: format!("{:02}:30", 30 - i),
            channel: if i % 2 == 0 { "CCTV-1 综合" } else { "CCTV-13 新闻" }.to_string(),
            upload_time: format!("2026-12-{i:02} 19:00"),
            ..Default::default()
        })
        .collect();
    app.source.resources = rows::search_rows(&items);
    app.source.resource_hint = format!("共 {} 条（演示数据）", items.len());

    let episodes: Vec<cctv_core::model::Episode> = (1..=20)
        .map(|i| cctv_core::model::Episode {
            guid: format!("GUIDEP{i:04}"),
            title: format!("第 {i} 期  2026-12-{i:02}"),
            url: format!("https://tv.cctv.com/2026/12/{i:02}/VIDEep{i}.shtml"),
            sc: "新闻联播".to_string(),
            length: format!("{:02}:00", 30 - (i % 10)),
            date: format!("2026-12-{i:02}"),
            part: i as i64,
            ..Default::default()
        })
        .collect();
    app.source.episodes = episodes;
    app.source.episode_title = "新闻联播（演示）".to_string();
    app.source.episode_hint = "20 期（演示数据）".to_string();
    app.source.selected_episodes = vec![0, 2, 4];
}

#[cfg(not(feature = "demo-data"))]
pub fn inject(_app: &mut App) {}

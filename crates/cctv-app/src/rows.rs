//! 列表行的构造（对应旧版 `src/lib/rows.ts`）。
//!
//! 纯函数，与状态解耦：只负责把模型变成「标题 + 副标题 + 徽标」。

use cctv_core::model::{Album, Column, Episode, SearchItem};

use crate::state::{ResourceRow, RowPayload};

/// 把搜索结果转成左列表行。
pub fn search_row(item: &SearchItem, index: usize) -> ResourceRow {
    let key = if item.id.is_empty() {
        format!("search-{index}")
    } else {
        format!("search-{}", item.id)
    };
    let subtitle = join_non_empty(&[
        item.channel.clone(),
        item.upload_time.clone(),
        item.duration.clone(),
    ]);
    ResourceRow {
        key,
        title: item.title.clone(),
        subtitle: subtitle.clone(),
        col_a: item.channel.clone(),
        col_b: join_non_empty(&[item.upload_time.clone(), item.duration.clone()]),
        badge: None,
        disabled: false,
        payload: RowPayload::Search(item.clone()),
    }
}

/// 把专辑转成左列表行。
pub fn album_row(album: &Album, index: usize) -> ResourceRow {
    let mut parts = vec![
        album.year.clone(),
        album.area.clone(),
        album.sc.clone(),
    ];
    if album.count > 0 {
        parts.push(format!("{} 集", album.count));
    }
    let key = if album.album_id.is_empty() {
        format!("album-{index}")
    } else {
        format!("album-{}", album.album_id)
    };
    ResourceRow {
        key,
        title: album.title.clone(),
        subtitle: join_non_empty(&parts),
        col_a: join_non_empty(&[album.year.clone(), album.area.clone()]),
        col_b: {
            let mut b = vec![album.sc.clone()];
            if album.count > 0 {
                b.push(format!("{} 集", album.count));
            }
            join_non_empty(&b)
        },
        badge: if album.fc == "4K专区" {
            Some("4K".to_string())
        } else {
            None
        },
        disabled: false,
        payload: RowPayload::Album(album.clone()),
    }
}

/// 把栏目转成左列表行。
pub fn column_row(column: &Column, index: usize) -> ResourceRow {
    let key = if !column.topic_id.is_empty() {
        format!("column-{}", column.topic_id)
    } else if !column.site.is_empty() {
        format!("column-{}", column.site)
    } else {
        format!("column-{index}")
    };
    ResourceRow {
        key,
        title: column.name.clone(),
        subtitle: join_non_empty(&[
            column.channel.clone(),
            column.fc.clone(),
            column.sc.clone(),
        ]),
        col_a: column.channel.clone(),
        col_b: join_non_empty(&[column.fc.clone(), column.sc.clone()]),
        badge: if column.topic_id.is_empty() {
            Some("无往期接口".to_string())
        } else {
            None
        },
        disabled: column.topic_id.is_empty(),
        payload: RowPayload::Column(column.clone()),
    }
}

/// 把剧集转成左列表行（4K 专区的专辑用不到，但保持与旧版一致）。
pub fn video_row(episode: &Episode, index: usize) -> ResourceRow {
    let key = if !episode.guid.is_empty() {
        format!("video-{}", episode.guid)
    } else if !episode.video_id.is_empty() {
        format!("video-{}", episode.video_id)
    } else {
        format!("video-{index}")
    };
    ResourceRow {
        key,
        title: episode.title.clone(),
        subtitle: join_non_empty(&[
            episode.sc.clone(),
            episode.length.clone(),
            episode.date.clone(),
        ]),
        col_a: episode.sc.clone(),
        col_b: join_non_empty(&[episode.length.clone(), episode.date.clone()]),
        badge: None,
        disabled: false,
        payload: RowPayload::Search(SearchItem {
            id: episode.video_id.clone(),
            title: episode.title.clone(),
            url: episode.url.clone(),
            image: episode.image.clone(),
            duration: episode.length.clone(),
            channel: episode.sc.clone(),
            ..Default::default()
        }),
    }
}

/// 期数展示：有真实期号就用期号，否则用列表序号。
pub fn episode_number(episode: &Episode, index: usize) -> String {
    if episode.part > 0 {
        episode.part.to_string()
    } else {
        (index + 1).to_string()
    }
}

/// 拼接非空片段，用 ` · ` 分隔。
fn join_non_empty(parts: &[String]) -> String {
    parts
        .iter()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" · ")
}

/// 批量构造搜索结果行。
pub fn search_rows(items: &[SearchItem]) -> Vec<ResourceRow> {
    items
        .iter()
        .enumerate()
        .map(|(index, item)| search_row(item, index))
        .collect()
}

/// 批量构造专辑行。
pub fn album_rows(items: &[Album]) -> Vec<ResourceRow> {
    items
        .iter()
        .enumerate()
        .map(|(index, album)| album_row(album, index))
        .collect()
}

/// 批量构造栏目行。
pub fn column_rows(items: &[Column]) -> Vec<ResourceRow> {
    items
        .iter()
        .enumerate()
        .map(|(index, column)| column_row(column, index))
        .collect()
}

/// 批量构造剧集行（听音节目用）。
pub fn episode_rows(items: &[Episode]) -> Vec<ResourceRow> {
    items
        .iter()
        .enumerate()
        .map(|(index, episode)| video_row(episode, index))
        .collect()
}

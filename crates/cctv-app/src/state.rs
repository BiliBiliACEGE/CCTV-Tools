//! 应用状态：来源浏览、下载任务、设置。
//!
//! 对应旧版 Vue 的 `stores/source.ts` + `stores/download.ts` + `stores/app.ts`，
//! 但状态直接由 egui 的立即模式持有，不再需要 Pinia。

use std::collections::HashMap;

use cctv_core::model::{Album, Column, Episode, Quality};


/// 下载通道。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// 标准通道：明文档位直下 + ffmpeg 转封装
    Standard,
    /// 高清通道：CDP 驱动浏览器解密 720P
    Hd,
    /// 听音通道：明文音频直下为 m4a
    Audio,
}

impl Channel {
    pub const ALL: [Channel; 3] = [Channel::Standard, Channel::Hd, Channel::Audio];

    pub fn label(self) -> &'static str {
        match self {
            Channel::Standard => "标准",
            Channel::Hd => "高清",
            Channel::Audio => "听音",
        }
    }

    /// 与后端 `DownloadRequest.channel` 对应的字符串。
    pub fn as_str(self) -> &'static str {
        match self {
            Channel::Standard => "standard",
            Channel::Hd => "hd",
            Channel::Audio => "audio",
        }
    }
}

/// 列表行：左列表的资源条目。
#[derive(Debug, Clone)]
pub struct ResourceRow {
    pub key: String,
    pub title: String,
    /// 全部次要信息拼成的一行（悬停卡片用）
    pub subtitle: String,
    /// 表格第二列
    pub col_a: String,
    /// 表格第三列
    pub col_b: String,
    /// 徽标，如「4K」「无往期接口」
    pub badge: Option<String>,
    /// 该行是否不可用（如栏目没有往期接口）
    pub disabled: bool,
    /// 载荷：搜索结果 / 专辑 / 栏目
    pub payload: RowPayload,
}

/// 行载荷：三种来源共用一个枚举，避免在 UI 里做向下转型。
#[derive(Debug, Clone)]
pub enum RowPayload {
    Search(cctv_core::model::SearchItem),
    Album(Album),
    Column(Column),
}

/// 日志级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Ok,
    Error,
}

impl LogLevel {
    pub fn parse(text: &str) -> Self {
        match text {
            "ok" => LogLevel::Ok,
            "error" => LogLevel::Error,
            _ => LogLevel::Info,
        }
    }
}

/// 应用内的一条日志。
#[derive(Debug, Clone)]
pub struct LogEntry {
    pub level: LogLevel,
    pub message: String,
}

/// 下载任务状态。
#[derive(Debug)]
pub struct DownloadState {
    pub channel: Channel,
    pub output_dir: String,
    pub workers: usize,
    pub hd_seconds: f64,
    pub busy: bool,
    pub status: String,
    pub percent: f64,
    pub logs: Vec<LogEntry>,
    /// 是否显示下载条里的日志区（设置项，默认开）
    pub show_logs: bool,
    /// 用户自定义高清浏览器路径（空 = 自动探测）
    pub hd_browser: String,
}

impl Default for DownloadState {
    fn default() -> Self {
        DownloadState {
            channel: Channel::default(),
            output_dir: String::new(),
            workers: 8,
            hd_seconds: 0.0,
            busy: false,
            status: String::new(),
            percent: 0.0,
            logs: Vec::new(),
            show_logs: true,
            hd_browser: String::new(),
        }
    }
}

impl Default for Channel {
    fn default() -> Self {
        Channel::Standard
    }
}

/// 来源浏览状态：五种模式的参数、双列表、勾选、清晰度。
#[derive(Debug, Default)]
pub struct SourceState {
    // 参数
    pub keyword: String,
    pub lib_category: String,
    pub lib_category_options: Vec<String>,
    pub lib_year: String,
    pub lib_sc: String,
    pub column_input: String,
    /// 栏目大全的模糊搜索关键词
    pub column_search: String,
    pub direct_link: String,
    pub col_category: String,
    pub col_channel: String,
    pub col_categories: Vec<String>,
    pub col_channels: Vec<String>,
    pub ting_sections: Vec<String>,
    pub ting_section: String,
    /// 栏目往期年份范围：all / 10 / 5 / 3 / 1
    pub column_range: String,
    /// 右列表筛选与排序（栏目往期用）
    pub episode_keyword: String,
    pub episode_year: String,
    pub episode_order_desc: bool,

    // 左列表
    pub resources: Vec<ResourceRow>,
    pub resource_hint: String,
    pub resource_loading: bool,
    pub active_resource_key: Option<String>,

    // 右列表
    pub episodes: Vec<Episode>,
    pub episode_title: String,
    pub episode_hint: String,
    pub episode_loading: bool,
    /// 已勾选的剧集下标（对应 `episodes` 的下标）
    pub selected_episodes: Vec<usize>,

    // 清晰度
    pub qualities: Vec<Quality>,
    /// "auto" 或具体码率代号
    pub quality_br: String,
    pub probing: bool,
}

impl SourceState {
    pub fn new() -> Self {
        SourceState {
            lib_category: "电视剧".to_string(),
            lib_category_options: vec![
                "电视剧".to_string(),
                "动画片".to_string(),
                "纪录片".to_string(),
                "特别节目".to_string(),
            ],
            ting_sections: vec![
                "首页".to_string(),
                "热听榜".to_string(),
                "历史".to_string(),
                "电视剧".to_string(),
                "全部".to_string(),
                "文化".to_string(),
                "健康课堂".to_string(),
                "戏曲".to_string(),
                "听书社区".to_string(),
            ],
            ting_section: "首页".to_string(),
            col_category: "全部".to_string(),
            col_channel: "全部".to_string(),
            column_range: "all".to_string(),
            episode_year: "all".to_string(),
            quality_br: "auto".to_string(),
            ..Default::default()
        }
    }

    /// 当前模式下非加密的清晰度。
    pub fn plain_qualities(&self) -> Vec<&Quality> {
        self.qualities.iter().filter(|q| !q.encrypted).collect()
    }

    /// 当前模式下加密的清晰度。
    pub fn enc_qualities(&self) -> Vec<&Quality> {
        self.qualities.iter().filter(|q| q.encrypted).collect()
    }

    /// 按当前通道筛选清晰度。
    pub fn current_qualities(&self, channel: Channel) -> Vec<&Quality> {
        if channel == Channel::Hd {
            self.enc_qualities()
        } else {
            self.plain_qualities()
        }
    }

    /// 右列表的可见条目：保留原始下标，筛选不会打乱勾选状态。
    pub fn visible_episodes(&self, is_column: bool) -> Vec<(usize, &Episode)> {
        let indexed: Vec<(usize, &Episode)> =
            self.episodes.iter().enumerate().collect();
        if !is_column {
            return indexed;
        }
        let kw = self.episode_keyword.trim().to_lowercase();
        let mut list = indexed;
        if !kw.is_empty() {
            list.retain(|(_, episode)| {
                [
                    episode.title.clone(),
                    episode.date.clone(),
                    episode.brief.clone(),
                    episode.sc.clone(),
                ]
                    .join(" ")
                    .to_lowercase()
                    .contains(&kw)
            });
        }
        if self.episode_year != "all" {
            list.retain(|(_, episode)| episode.date.starts_with(&self.episode_year));
        }
        if !self.episode_order_desc {
            list.reverse();
        }
        list
    }

    /// 可选的年份（由已有往期推出，倒序）。
    pub fn episode_years(&self) -> Vec<String> {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for episode in &self.episodes {
            let year: &str = episode.date.get(..4).unwrap_or("");
            if year.len() == 4 && year.chars().all(|c| c.is_ascii_digit()) {
                *counts.entry(year).or_insert(0) += 1;
            }
        }
        let mut years: Vec<String> = counts.keys().map(|y| (*y).to_string()).collect();
        years.sort_by(|a, b| b.cmp(a));
        years
    }

    pub fn is_selected(&self, index: usize) -> bool {
        self.selected_episodes.contains(&index)
    }

    pub fn toggle_selected(&mut self, index: usize) {
        if let Some(pos) = self.selected_episodes.iter().position(|&i| i == index) {
            self.selected_episodes.remove(pos);
        } else {
            self.selected_episodes.push(index);
        }
    }

    /// 切换模式时清空上一个模式已加载的列表与选择。
    pub fn clear_content(&mut self) {
        self.resources.clear();
        self.resource_hint.clear();
        self.active_resource_key = None;
        self.episodes.clear();
        self.episode_title.clear();
        self.episode_hint.clear();
        self.selected_episodes.clear();
        self.qualities.clear();
        self.quality_br = "auto".to_string();
        self.episode_keyword.clear();
        self.episode_year = "all".to_string();
    }
}

/// 应用的持久化设置。
///
/// 主题与表格列宽都不在这里：它们由 egui 的持久化内存负责，eframe 会随
/// [`eframe::App::persist_egui_memory`] 一起写进 `%APPDATA%\<app_id>\data\app.ron`
/// （`TableState` 存的是它自己的类型，外部按别的类型读是读不到的）。
/// 旧配置里的 `theme` 字段已废弃，serde 默认会忽略未知字段。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Config {
    pub output_dir: String,
    pub workers: usize,
    pub hd_browser: String,
    /// 字号缩放系数（1.0 = 默认）。旧配置没有这个字段时用默认值。
    #[serde(default = "default_font_scale")]
    pub font_scale: f32,
    /// 是否显示下载日志区。旧配置缺这个字段时默认开启。
    #[serde(default = "default_true")]
    pub show_logs: bool,
}

fn default_font_scale() -> f32 {
    1.0
}

fn default_true() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Config {
            output_dir: String::new(),
            workers: 8,
            hd_browser: String::new(),
            font_scale: default_font_scale(),
            show_logs: true,
        }
    }
}

/// 设置文件的存放位置：`%APPDATA%\CCTVToolbox\config.json`。
pub fn config_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(std::path::PathBuf::from(base).join("CCTVToolbox").join("config.json"))
}

pub fn load_config() -> Config {
    let Some(path) = config_path() else {
        return Config::default();
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return Config::default();
    };
    // 记事本 / PowerShell 5 存 UTF-8 会带 BOM，serde_json 遇到会直接报错，
    // 那样用户手改过的配置就被静默丢弃了。先剥掉 BOM。
    let bytes = bytes
        .strip_prefix(&[0xEF, 0xBB, 0xBF][..])
        .unwrap_or(&bytes);
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Config::default();
    };
    // 配置损坏时退回默认值，不让应用起不来
    serde_json::from_str(text).unwrap_or_default()
}

pub fn save_config(config: &Config) {
    let Some(path) = config_path() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(config) {
        let _ = std::fs::write(&path, text);
    }
}

/// 把勾选的剧集转成下载条目。
///
/// 与旧版一致：一次下载多于一个条目时才带上专辑名（用于建子目录）。
pub fn to_download_items(source: &SourceState, album_title: &str) -> Vec<crate::service::DownloadItem> {
    let multiple = source.selected_episodes.len() > 1;
    source
        .selected_episodes
        .iter()
        .filter_map(|&index| source.episodes.get(index))
        .map(|episode| crate::service::DownloadItem {
            guid: episode.guid.clone(),
            title: episode.title.clone(),
            album_title: if multiple {
                album_title.to_string()
            } else {
                String::new()
            },
            page_url: episode.url.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 日志区默认要开着：用户报告过「日志区看不见」。
    #[test]
    fn show_logs_defaults_to_true() {
        assert!(Config::default().show_logs);
        assert!(DownloadState::default().show_logs);
    }

    /// 旧配置文件里没有 show_logs 字段时，不能因此把日志关掉。
    #[test]
    fn missing_show_logs_field_falls_back_to_true() {
        let old = r#"{"output_dir":"D:/x","workers":8,"hd_browser":"","font_scale":1.0}"#;
        let cfg: Config = serde_json::from_str(old).expect("旧配置应能解析");
        assert!(cfg.show_logs, "缺字段时应默认开启日志");
        assert_eq!(cfg.workers, 8);
    }

    /// show_logs=false 要能解析出来（用户手动关掉后重启应保持）。
    #[test]
    fn explicit_show_logs_false_is_kept() {
        let json = r#"{"output_dir":"","workers":8,"hd_browser":"","font_scale":1.0,"show_logs":false}"#;
        let cfg: Config = serde_json::from_str(json).expect("配置应能解析");
        assert!(!cfg.show_logs);
    }

    /// 配置往返：写进去再读出来，show_logs 不应丢失。
    #[test]
    fn show_logs_survives_roundtrip() {
        let mut cfg = Config::default();
        cfg.show_logs = false;
        let text = serde_json::to_string(&cfg).expect("应能序列化");
        let back: Config = serde_json::from_str(&text).expect("应能反序列化");
        assert!(!back.show_logs);
    }

    /// 配置里的 show_logs 要能落到运行时的下载状态上。
    #[test]
    fn config_show_logs_drives_download_state() {
        let mut cfg = Config::default();
        cfg.show_logs = false;
        let download = DownloadState {
            show_logs: cfg.show_logs,
            ..Default::default()
        };
        assert!(!download.show_logs);
    }
}


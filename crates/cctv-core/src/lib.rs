//! 央视工具箱 —— 核心库（无 UI 依赖）。
//!
//! 模块划分：
//! * [`http`]      —— 浏览器一致性请求头、重试、并发映射、EcoQoS 关闭
//! * [`cctv`]      —— 央视网接口客户端（搜索 / 片库 / 栏目 / 栏目大全 / 4K / 听音 / 视频源）
//! * [`download`]  —— HLS 并发分片下载、合并与 ffmpeg 转封装
//! * [`hd`]        —— 高清（720P）浏览器解密通道
//! * [`preview`]   —— 视频预览（取帧 + 外部播放器）
//! * [`ffmpeg`]    —— ffmpeg / ffplay 探测与调用
//! * [`cdp`]       —— 极简 Chrome DevTools Protocol 客户端
//!
//! 本 crate 只依赖 tokio / reqwest 等通用库，不依赖任何 GUI 或 webview 框架。

pub mod cctv;
pub mod cdp;
pub mod download;
pub mod error;
pub mod ffmpeg;
pub mod hd;
pub mod http;
pub mod model;
pub mod preview;
pub mod util;

#[cfg(test)]
mod smoke;

pub use error::{Error, Result};

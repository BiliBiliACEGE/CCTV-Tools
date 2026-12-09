//! 各个来源视图。
//!
//! 每个视图负责自己的参数条与数据加载，共用 `widgets::workspace` 的双列表布局。

pub mod column;
pub mod fourk;
pub mod library;
pub mod preview;
pub mod search;
pub mod settings;
pub mod ting;

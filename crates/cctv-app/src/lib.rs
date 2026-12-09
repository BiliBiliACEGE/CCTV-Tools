//! 央视工具箱的库入口。
//!
//! 这里只暴露不依赖 egui 的部分（服务层与状态），
//! 好处是集成测试能直接调真实下载链路，不必去驱动 GUI。

pub mod service;
pub mod state;

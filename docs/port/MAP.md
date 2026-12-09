# 重写地图（MAP）

> 目标：把 Tauri v2 + Vue 3 的央视工具箱重写为 **纯 Rust + egui** 桌面应用（版本 4.0.0），
> 产物中不再有 WebView、HTML/CSS/JS 与 Node 构建链。
> 计划与决策见 [DECISIONS.md](DECISIONS.md)，术语见 [GLOSSARY.md](GLOSSARY.md)。
> 本文件只做索引与状态，不复制其他文件的内容。

## 当前状态

- 分支：`egui-rewrite`（主线 `main` 仍为 3.0.0 Tauri 版）
- 阶段：**U0–U13 全部完成**，旧的 `src/`、`src-tauri/`、Node 构建文件已删除
- 已验证：
  - `cargo check` 双 crate 零错误零警告
  - 真实网络端到端测试 2 项通过（搜索 141525 条；清晰度 850/450 明文、1200/2000 加密）
  - release 构建 `target/release/cctv-toolbox.exe`（15.4 MB）可独立运行，
    二进制内**不含 WebView2 / Tauri 任何痕迹**
  - 截图：`docs/port/shot-06.png`（debug）、`docs/port/shot-release.png`（release）

## 单元与状态

| 单元 | 内容 | 状态 |
| --- | --- | --- |
| U0 | `crates/cctv-core`：cctv/、http、download、hd、cdp、ffmpeg、preview、model、util 逐字搬运（9 个核心模块与旧版差异 0 行） | **done** |
| U1 | `crates/cctv-app` 骨架：窗口、内嵌 CJK 字体、深/浅主题、侧栏、自绘标题栏 | **done** |
| U2 | 服务层：`commands.rs` → 无框架 `service.rs` + mpsc 事件 | **done** |
| U3 | 应用状态与设置持久化（`%APPDATA%\CCTVToolbox\config.json`） | **done** |
| U4 | 搜索视图（关键词搜索 + 直接链接解析 + 行选择） | **done** |
| U5 | 片库视图（分类/题材/年份筛选） | **done** |
| U6 | 栏目视图（栏目名解析 + 全部往期 + 栏目大全 + 往期范围） | **done** |
| U7 | 听音视图（9 分区 + guid 补齐 + 音频下载） | **done** |
| U8 | 4K 专区视图 | **done** |
| U9 | 下载条（通道/并发/清晰度/进度/日志/取消） | **done** |
| U10 | 预览弹窗（取帧 + 时间点拖动 + 另存 + 外部播放器） | **done** |
| U11 | 设置视图（输出目录、并发、高清浏览器、主题、环境自检） | **done** |
| U12 | 核心回归测试（`crates/cctv-core/tests/e2e.rs` 联网端到端） | **done** |
| U13 | 清理 `src/`、`src-tauri/`、Node 构建文件；4.0.0；便携 exe | **done** |

## 已知差异（相对 3.0.0）

- 窗口内 hls.js 实时播放 → ffmpeg 取帧预览 + 外部播放器（ADR-004）
- 无「禁右键 / 禁开发者工具」逻辑：不再有 webview，该问题不存在
- 没有 Windows 安装包：只有便携 exe（ADR-007，后续补）

## 范围外

- 窗口内实时播放 HLS（ADR-004）
- Windows 安装包（ADR-007）
- 移动端 / 跨平台适配（仅在 Windows 上验证）

## 已知约束

- `rust-anything` 的 `bridge/record/diff/gate` 面向非 Rust 源语言，本项目的源语言是 Rust，
  故不适用；`app record/replay` 只支持 CLI/HTTP/库，GUI 不适用（ADR-003、ADR-006）。
- crates.io 直连不稳定，本机 `cargo` 已配置 rsproxy 镜像（`D:\Rust\.cargo\config.toml`），
  该配置在仓库外，不影响其他机器。


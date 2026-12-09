# 决策记录（ADR）

> 本文件是本次「Tauri + Vue → Rust + egui」重写的唯一决策来源。编号只增不改；
> 改变决定时新增一条 ADR 并在旧条目写 `superseded by ADR-xxx`。

## ADR-001: 用 egui + eframe 重写 GUI，彻底移除 webview

Status: accepted (2026-12-08)

Context: 现版本是 Tauri v2（Rust 后端 + Vue 3 前端 + 系统 WebView）。用户要求用 Rust + egui
重写并抛弃 Tauri 等 web 框架，即产物中不再有 WebView2、HTML/CSS/JS 与 Node 构建链。

Decision: GUI 用 `eframe`（egui 的官方原生窗口封装），单一 Rust 二进制，无 webview、无前端构建步骤。

Consequences: 界面全部改为立即模式 GUI，需要重写约 3.5k 行 Vue/TS；不能用 `<video>`/hls.js
（见 ADR-004）；打包体积与启动方式随之改变。

## ADR-002: 拆成 cctv-core（无 UI）+ cctv-app（egui）

Status: accepted (2026-12-08)

Context: 现有 5409 行 Rust 后端里，Tauri 只出现在 `commands.rs`（29 处）、`lib.rs`（8 处）、
`error.rs`（1 处）；`cctv/`、`download`、`hd`、`cdp`、`ffmpeg`、`preview`、`http`、`model`、
`util` 与 Tauri 完全无关。这部分的业务价值最高、风险最大，应当原样复用而不是重写。

Decision: Cargo workspace 两个 crate：
- `crates/cctv-core`：领域逻辑，逐字搬运，只把 `Error` 的 serde impl 保留（供模型序列化），
  模块名与函数签名保持不变；
- `crates/cctv-app`：egui 界面 + 任务编排（原 `commands.rs` 的职责）。

Consequences: 领域逻辑的回归风险接近零；`commands.rs` 需要改写为「无 Tauri 的服务层」，
`AppHandle.emit` 换成 mpsc 事件通道（ADR-009）。

## ADR-003: 端口产物放在 docs/port/，应用直接替换 src-tauri 与 src

Status: accepted (2026-12-08)

Context: rust-anything 的 whole-app 约定把 MAP/DECISIONS/研究笔记放在 `<repo>/rust/`，因为
`rust/app` 需要与原始实现并存。用户明确选择「直接替换 src-tauri 与 src」，仓库里不再保留
Tauri 版目录。

Decision: 计划类产物放 `docs/port/`（MAP.md / DECISIONS.md / GLOSSARY.md / research/），
代码放 `crates/`；`src/`（Vue）与 `src-tauri/` 在切换时删除，旧实现只保留在 git 历史与标签中。

Consequences: 偏离 skill 的默认目录约定，故记录于此；`rust-anything` 的 `obligations`/`app
replay` 等按 `rust/` 路径工作的命令不适用，验证改为 ADR-006 的方式。

## ADR-004: 预览 = 外部播放器 + ffmpeg 取帧，不做窗口内实时播放

Status: accepted (2026-12-08)

Context: 现版本的「窗口内预览」由 hls.js 在 WebView 里播放 HLS 实现。egui 没有网页播放器，
内嵌实时播放需要自建 ffmpeg 解码 → 帧上屏 → 音频同步的播放器，工作量与 CPU 开销都很大。

Decision: v1 保留外部播放器（ffplay / mpv / PotPlayer / VLC，已有实现）与 ffmpeg 取帧预览
（`preview::grab_frame_data_url` 返回 PNG data URL，egui 解码成纹理显示，可拖动时间点重取）。
窗口内实时播放不在本次范围内。

Consequences: 与 3.0.0 相比，「点开即播」退化为「取帧看画面 + 一键拉起外部播放器」；
如后续需要，可单独立项做内嵌播放。

## ADR-005: 功能全量保留

Status: accepted (2026-12-08)

Context: 3.0.0 有 6 个视图（搜索 / 片库 / 栏目 / 听音 / 4K / 设置）、下载队列、日志、深浅主题。

Decision: 全部保留，行为对齐 3.0.0；不为缩小工作量砍功能。悬停卡（HoverCard）保留为
「悬停延迟弹出的信息浮层」。

Consequences: UI 工作量约为全量，但功能对等，用户切换无落差。

## ADR-006: 验证方式 = 域逻辑逐字复用 + 快照测试 + 端到端冒烟

Status: accepted (2026-12-08)

Context: rust-anything 的 `app record/replay` 只支持 CLI、HTTP 服务与库；本应用是 GUI，
没有可重放的外部输入输出。同时源语言（后端）本身就是 Rust，`bridge/record/diff` 的跨语言
验证链路不适用。

Decision:
1. `cctv-core` 的领域逻辑逐字搬运，重构前后用 `cargo test` 的解析快照测试（录制的接口响应
   → 解析结果 JSON）证明行为未变；
2. 关键路径（搜索、取清晰度、音频下载）跑真实网络的端到端冒烟，产物文件与体积作为判据；
3. UI 以构建通过 + 手工冒烟 + 截图为判据。

Consequences: 没有自动化的 UI 回归；领域逻辑的回归由测试兜底。

## ADR-007: 版本 4.0.0，先交付便携 exe

Status: accepted (2026-12-08)

Decision: 版本号从 3.0.0 升到 4.0.0（架构级重写）；先交付单文件便携 exe，
Windows 安装包（NSIS/WiX）作为后续项，不阻塞主线。

Consequences: `tauri build` 的 NSIS 链路随 Tauri 一起废弃，安装包需要新方案。

## ADR-008: 内嵌 CJK 子集字体

Status: accepted (2026-12-08)

Context: egui 自带字体不含中文，界面会显示方块；依赖系统字体（微软雅黑）会让不同机器
显示不一致，且雅黑不可再分发。

Decision: 内嵌 Noto Sans SC（SIL OFL 1.1 许可，可再分发）的 CJK 子集：
拉丁 + 标点 + CJK 统一汉字 BMP + 兼容汉字，`pyftsubset` 生成后约 7.5 MB。

Consequences: 二进制增大约 7.5 MB；任何机器显示一致。后续如需瘦身，可再按实际字频裁剪。

## ADR-009: 线程模型 = 单 tokio 运行时 + mpsc 事件回 UI

Status: accepted (2026-12-08)

Context: 原实现用 Tauri 命令 + `app.emit("download:progress" | "download:log" | "download:done")`
把长任务进度推给前端。

Decision: 应用启动时建一个多线程 tokio Runtime；所有长任务 `runtime.spawn`；进度/日志通过
`std::sync::mpsc::Sender<AppEvent>` 发回 UI 线程，UI 每帧 `try_recv` 排空并用
`ctx.request_repaint()` 唤醒。取消沿用 `Arc<AtomicBool>` 开关。

Consequences: 与原 `commands.rs` 结构一一对应，改动局限在「发送端替换」。

## ADR-010: 设置持久化到 %APPDATA%/CCTVToolbox/config.json

Status: accepted (2026-12-08)

Context: 原版设置（主题、输出目录、并发数、高清浏览器路径）在 localStorage 与运行时状态里。

Decision: 统一存 `%APPDATA%\CCTVToolbox\config.json`（serde_json），启动读取、改动即存。

Consequences: 桌面应用的常规做法，跨版本可迁移；不再依赖 webview 存储。

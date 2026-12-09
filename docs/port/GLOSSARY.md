# 术语表（GLOSSARY）

原实现的领域术语，以及它在 Rust 侧的对应名称。所有单元必须用同一套叫法。

| 术语 | 含义 | Rust 侧名称 |
| --- | --- | --- |
| 片库 | 央视网片库分类浏览（电视剧/动画片/纪录片/特别节目） | `cctv::library`，模型 `Album` |
| 专辑 | 片库里的一个合集（一部剧） | `Album`，字段 `album_id` |
| 剧集 | 专辑下的一集 | `Episode`，字段 `guid` |
| 栏目 | 央视网栏目页（如《新闻联播》） | `cctv::column`，模型 `Column` |
| 往期 | 栏目历史各期列表 | `column::list_all`，模型 `ColumnItem` |
| 栏目大全 | `columnSearch` 接口按分类/频道列出的 346+ 栏目快照 | `cctv::columns_dir`，`data/columns.json` |
| 听音 | 听音专区（播客/评书/戏曲/文化），纯音频 | `cctv::ting`，模型 `TingItem` |
| 4K 专区 | `getLastVideoList4K` 的蓝光 1080P 明文片源 | `cctv::fourk` |
| 视频标识 | 央视的视频 GUID（形如 `GUID...`） | `guid` |
| 清晰度档位 | 视频的可选码率档（360P/720P/1080P…） | `model::Quality`，字段 `br` |
| 标准通道 | 明文档位直下 + ffmpeg 转封装 | `download::download_video`，`channel = "plain"` |
| 高清通道 | enc/h5e 私有加密流，需 CDP 驱动浏览器解密（720P） | `hd::`，`channel = "hd"` |
| 听音通道 | 明文音频直下为 m4a | `download::download_audio`，`channel = "audio"` |
| 分片 | HLS 的 ts/m4s 片段 | `segment` |
| 转封装 | 分片合并后无损封装为 MP4 | `remux`（调用 ffmpeg `-c copy`） |
| 取帧 | 从视频流抓一帧成图 | `preview::grab_frame_data_url`，`ffmpeg::grab_frame` |
| 外部播放器 | ffplay / mpv / PotPlayer / VLC | `preview::PlayerInfo`，`preview::play` |
| 下载任务 | 一次批量下载（含取消开关） | `AppState.cancel: Arc<AtomicBool>`，事件 `AppEvent` |
| 浏览器一致性 | 请求头伪装成浏览器（UA/Referer/Origin） | `http::` |
| 生态节流 | Windows 后台进程降速（EcoQoS） | `http::disable_power_throttling` |

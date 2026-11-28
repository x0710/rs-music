<div align="center">
  <img src="crates/rs-music-gui/assets/rs-music.svg" width="128" alt="rs-music 图标">
  <h1>rs-music</h1>
  <p>使用 Rust、egui 和 eframe 开发的原生桌面音乐播放器。</p>
  <p><a href="README.md">English</a> · <strong>简体中文</strong></p>
  <p><code>Rust 2024</code> · <code>Windows</code> · <code>Linux</code> · <code>GPL-3.0-or-later</code></p>
</div>

---

rs-music 把本地曲库、在线发现、可配置音源、同步歌词和统一播放队列放进一个轻量的原生应用，使用体验参考了 [LX Music](https://github.com/lyswhut/lx-music-desktop)。

## ✨ 功能亮点

| | 功能 | 说明 |
| --- | --- | --- |
| 🎧 | 本地曲库 | 导入文件、递归扫描文件夹，也可以直接拖放音乐。 |
| 🌐 | 音乐大厅 | 浏览网易云、QQ 音乐、酷狗和酷我的榜单与网友歌单。 |
| 🔌 | 灵活音源 | 从文件或直链导入 LX 脚本、LX 导出包和 JSON 音源。 |
| 🔁 | 自动换源 | 自动尝试兼容音源，并明确显示本次播放真正使用的来源。 |
| 🎼 | 歌词与封面 | 同步歌词、卡拉 OK 扫色、透明字幕窗口和本地/在线封面。 |
| 💾 | 智能下载 | 边下边播、复用有效缓存，并将音频和匹配歌词保存到本地。 |

本地歌曲和在线歌曲共用一个队列。双击歌曲会加入队列并播放；点击 **播放** 只播放该歌曲，不改变队列。

## 🚀 快速开始

### 环境要求

- 稳定版 [Rust 工具链](https://www.rust-lang.org/tools/install)。
- Linux 需要 ALSA 开发库和 <code>pkg-config</code>。

在仓库根目录运行：

~~~sh
cargo run --release
~~~

Linux 默认使用原生 Wayland。纯 X11 环境可运行：

~~~sh
RS_MUSIC_WINDOW_BACKEND=x11 cargo run --release
~~~

<details>
<summary><strong>Linux 桌面入口、托盘、字体与媒体控制</strong></summary>

安装图标和桌面入口后，应用菜单与 Wayland 任务切换器即可正确匹配图标。桌面入口要求桌面会话的 <code>PATH</code> 中能找到 <code>rs-music</code>。

~~~sh
data_dir="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm644 crates/rs-music-gui/assets/rs-music.svg "$data_dir/icons/hicolor/scalable/apps/rs-music.svg"
install -Dm644 -t "$data_dir/applications" packaging/linux/*.desktop
~~~

Fontconfig 负责查找系统字体和中文回退字体。可在 **设置 → 界面** 中切换字体，选择会在重启后保留。

默认关闭窗口后会在系统托盘继续播放。可通过托盘恢复窗口或退出，也可在 **设置 → 界面 → 关闭窗口时** 修改行为。系统没有可用托盘时，关闭窗口会直接退出。

窗口显示或隐藏到托盘时都支持 MPRIS 和媒体键：

~~~sh
playerctl -p rs_music play-pause
playerctl -p rs_music next
playerctl -p rs_music stop
~~~

</details>

## 🧭 页面指南

| 页面 | 用途 |
| --- | --- |
| **曲库** | 浏览导入的本地音乐、按文件名筛选和管理文件。 |
| **队列** | 在同一队列管理本地与在线歌曲，并选择播放模式。 |
| **音乐大厅** | 浏览榜单和歌单、整张加入队列或访问原平台。 |
| **音乐搜索** | 按歌曲或歌手搜索，切换平台与音质，复用历史关键词。 |
| **设置** | 配置外观、下载、音源、搜索配置和自动换源。 |

### 播放

在线播放会在收到数据后尽快开始。播放栏分别显示播放进度和缓冲进度：

- 已知响应大小时显示缓冲字节数和百分比。
- 未知大小时显示已经接收的数据量。
- 下载完成且时长可用后可以拖动进度条。
- 加载期间主播放按钮会切换为 **停止加载**。
- 播放来源会区分首选音源、自动换源、直链和本地缓存。

启用自动换源后，兼容的 LX 音源会按完整下载成功次数从高到低尝试；同分保持原顺序，命中缓存不会影响排序。

### 歌词与封面

播放栏会显示封面和当前歌词。点击封面可进入大字歌词页面；启用 **字幕** 后会打开透明置顶窗口，用上下两行交替显示歌词。

- 带时间戳的歌词会随播放高亮和滚动；音频支持跳转时可以点击歌词行定位。
- 本地歌曲读取同目录下同名的 UTF-8 <code>.lrc</code> 文件，例如 <code>Song.flac</code> 对应 <code>Song.lrc</code>。
- 网易云歌曲按曲目 ID 获取歌词，其他平台会尽量按歌曲名和歌手匹配。
- 本地封面支持同名 <code>.jpg</code>、<code>.jpeg</code>、<code>.png</code> 文件以及音频内嵌的 JPEG/PNG。
- 在线歌曲优先使用平台封面，缺少时尝试匹配网易云版本。

## 🔌 在线音源

在 **设置 → 音源管理** 中可以导入、选择、复制原始链接或删除音源。支持：

- 最大 2 MiB 的 UTF-8 LX <code>.js</code> 文件。
- <code>.lx.json</code> 导出包。
- JSON 搜索或播放配置。
- 上述文件的 HTTP(S) 直链。

酷狗（<code>kg</code>）、酷我（<code>kw</code>）、咪咕（<code>mg</code>）、QQ 音乐（<code>tx</code>）和网易云音乐（<code>wy</code>）均有内置搜索；默认也可使用 iTunes 搜索。播放能力和音质取决于所选脚本及其上游服务。

### JSON 音源示例

~~~json
{
  "name": "My music catalog",
  "search_url": "https://music.example.com/search",
  "query_parameter": "q",
  "results": "/tracks",
  "title": "/title",
  "artist": "/artist",
  "audio_url": "/stream"
}
~~~

搜索使用 GET。<code>results</code> 指向结果数组，其他 JSON 指针相对于单条结果。若搜索只返回歌曲 ID，可增加：

~~~json
{
  "track_id": "/id",
  "playback": {
    "url": "https://music.example.com/play",
    "id_parameter": "id",
    "audio_url": "/url"
  }
}
~~~

JSON 音源要求使用 HTTPS 音频地址，单首在线音频的响应大小上限为 40 MiB。

## 💾 下载、缓存与数据

### 下载

- 音频和歌词保存可在 **设置 → 下载** 中分别开关，默认均开启。
- 常见 Linux 环境的默认目录是 <code>~/Music/rs-music</code>。
- 歌词与音频使用相同文件名，并以 <code>.lrc</code> 扩展名保存在同一目录。
- 不足 20 秒的歌曲不会写入缓存或自动保存；用户仍可点击 **保存到本地** 手动保留。

### 缓存

- 时长达到 20 秒的在线音频完整下载后缓存 14 天。
- 再次播放时会先检查有效缓存和已经保存的音频，再决定是否解析音源。
- 榜单、歌单列表和详情缓存 30 分钟，歌单封面缓存 7 天。
- LX 初始化响应可以跨重启复用。
- **设置 → 缓存** 支持按最近时间范围清理或全部清理。

### Linux 存储位置

应用会遵循 XDG 目录覆盖配置。

| 内容 | 默认位置 |
| --- | --- |
| 设置、音源、曲库与队列 | <code>~/.local/share/rs-music/state.json</code> |
| 搜索历史 | <code>~/.local/share/rs-music/search-history.json</code> |
| 保存的音频与歌词 | <code>~/Music/rs-music/</code> |
| 音频缓存 | <code>~/.cache/rs-music/audio/</code> |
| LX 初始化缓存 | <code>~/.cache/rs-music/lx-init-v1/</code> |
| 音乐大厅缓存 | <code>~/.cache/rs-music/discovery-v1/</code> |

## 🧰 问题排查

日志会写入标准错误。网络错误包含操作、目标主机和可用的底层原因，同时隐藏请求路径、查询参数与凭据。

~~~sh
RUST_LOG=warn,rs_music_gui=debug,rs_music_core=debug cargo run 2>rs-music.log
~~~

## 🛠 开发

[模块与维护指南](docs/architecture.md) 提供代码索引、在线播放流程和配置兼容性说明。

| Crate | 职责 |
| --- | --- |
| <code>rs-music-core</code> | 平台目录、LX 脚本、音频请求和歌词解析。 |
| <code>rs-music-gui</code> | 原生界面、播放、页面和歌词同步。 |
| <code>rs-music-storage</code> | 配置、历史记录、缓存和音频/歌词保存。 |

~~~sh
cargo fmt --all -- --check
cargo test --workspace
cargo build --workspace
~~~

后续计划包括自建歌单和逐字歌词。

## 📄 开源许可

rs-music 使用 [GNU 通用公共许可证第 3 版](LICENSE)，也可以选择自由软件基金会发布的任何后续版本（<code>GPL-3.0-or-later</code>）。第三方依赖和导入的音源脚本分别适用其各自许可证。

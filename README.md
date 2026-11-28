<div align="center">
  <img src="crates/rs-music-gui/assets/rs-music.svg" width="128" alt="rs-music logo">
  <h1>rs-music</h1>
  <p>A native desktop music player built with Rust, egui, and eframe.</p>
  <p><strong>English</strong> · <a href="README_CN.md">简体中文</a></p>
  <p><code>Rust 2024</code> · <code>Windows</code> · <code>Linux</code> · <code>GPL-3.0-or-later</code></p>
</div>

---

rs-music brings local files, online discovery, configurable music sources, synchronized lyrics, and a shared play queue into one lightweight native app. Its workflow is inspired by [LX Music](https://github.com/lyswhut/lx-music-desktop).

## ✨ Highlights

| | Feature | What it offers |
| --- | --- | --- |
| 🎧 | Local library | Import files, scan folders recursively, or drag and drop music into the app. |
| 🌐 | Music hall | Browse charts and community playlists from NetEase, QQ Music, Kugou, and Kuwo. |
| 🔌 | Flexible sources | Import LX scripts, LX exports, and JSON sources from a file or direct URL. |
| 🔁 | Automatic fallback | Try compatible LX sources automatically and show the source actually used for playback. |
| 🎼 | Lyrics and artwork | Timed lyrics, a transparent subtitle window, karaoke highlighting, and local or online covers. |
| 💾 | Smart downloads | Stream while downloading, reuse valid cache entries, and save audio with matching lyrics. |

The library and online results share one queue. Double-click a track to queue and play it, or use **Play** to listen without changing the queue.

## 🚀 Quick start

### Requirements

- A stable [Rust toolchain](https://www.rust-lang.org/tools/install).
- On Linux, ALSA development libraries and <code>pkg-config</code>.

Run from the repository root:

~~~sh
cargo run --release
~~~

Linux uses native Wayland by default. For an X11-only session:

~~~sh
RS_MUSIC_WINDOW_BACKEND=x11 cargo run --release
~~~

<details>
<summary><strong>Linux desktop, tray, fonts, and media controls</strong></summary>

Install the icon and desktop entries to make the launcher and Wayland task switcher match the application. The desktop entry expects the <code>rs-music</code> executable on the desktop session's <code>PATH</code>.

~~~sh
data_dir="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm644 crates/rs-music-gui/assets/rs-music.svg "$data_dir/icons/hicolor/scalable/apps/rs-music.svg"
install -Dm644 -t "$data_dir/applications" packaging/linux/*.desktop
~~~

Fontconfig supplies installed system fonts and Chinese glyph fallbacks. Choose a font under **Settings → Interface**; the selection persists across restarts.

Closing the window keeps playback running in the system tray by default. Use the tray menu to restore the window or quit, or change the behavior under **Settings → Interface → When closing the window**. If no tray host is available, closing the window exits the app.

MPRIS and media keys work while the window is open or hidden:

~~~sh
playerctl -p rs_music play-pause
playerctl -p rs_music next
playerctl -p rs_music stop
~~~

</details>

## 🧭 App guide

| Page | Purpose |
| --- | --- |
| **Library** | Browse imported local music, filter by filename, and manage files. |
| **Queue** | Manage local and online tracks together and choose a playback mode. |
| **Music hall** | Browse charts and playlists, queue a full playlist, or visit the original platform. |
| **Music search** | Search by song or artist, switch platform and quality, and reuse recent queries. |
| **Settings** | Configure appearance, downloads, sources, search catalogs, and automatic source switching. |

### Playback

Online audio starts playing as data arrives. The player bar shows playback and buffering separately:

- Known response sizes show buffered bytes and a percentage.
- Unknown sizes show the number of bytes received.
- Seeking becomes available after the download completes and duration is known.
- During loading, the main transport button becomes **Stop loading**.
- The displayed playback origin distinguishes the preferred source, an automatic fallback, a direct link, and local cache.

With automatic source switching enabled, compatible LX sources are tried in descending order of successful complete downloads. Ties keep their existing order, and cache hits do not affect the ranking.

### Lyrics and artwork

The player bar displays cover art and the current timed lyric. Click the cover to open the full lyric view, or enable **Subtitles** for a transparent always-on-top window with two alternating rows.

- Timed lyrics highlight and scroll with playback; click a timed line to seek when seeking is available.
- Local audio uses a same-name UTF-8 <code>.lrc</code> file, such as <code>Song.lrc</code> beside <code>Song.flac</code>.
- NetEase lyrics are fetched by track ID. Other platforms are matched by title and artist when possible.
- Local covers may be same-name <code>.jpg</code>, <code>.jpeg</code>, or <code>.png</code> files or embedded JPEG/PNG artwork.
- Online tracks use platform artwork when available and fall back to NetEase matching.

## 🔌 Online sources

Open **Settings → Sources** to import, select, copy the original URL of, or remove a source. Supported inputs include:

- UTF-8 LX <code>.js</code> files up to 2 MiB.
- <code>.lx.json</code> exports.
- JSON search or playback configurations.
- Direct HTTP(S) links to any of the above.

Built-in search covers Kugou (<code>kg</code>), Kuwo (<code>kw</code>), Migu (<code>mg</code>), QQ Music (<code>tx</code>), and NetEase (<code>wy</code>). iTunes search is available by default. Playback capability and quality depend on the selected script and its upstream service.

### JSON source example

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

Search uses GET. <code>results</code> points to the result array; the other JSON pointers are relative to each result. If search returns IDs, add:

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

JSON sources require HTTPS audio URLs. Each online audio response is limited to 40 MiB.

## 💾 Downloads, cache, and data

### Downloads

- Audio and lyric saving are independently configurable under **Settings → Downloads** and enabled by default.
- The default destination is <code>~/Music/rs-music</code> on a typical Linux setup.
- Lyrics are saved beside audio with the same filename and an <code>.lrc</code> extension.
- Tracks shorter than 20 seconds are not cached or saved automatically. **Save to Music** still allows an explicit manual save.

### Cache

- Complete online audio of at least 20 seconds is cached for 14 days.
- Playback checks valid cache and saved audio before resolving a source again.
- Chart, playlist, and playlist-detail data is cached for 30 minutes; covers are cached for 7 days.
- LX initialization responses may be reused across restarts.
- **Settings → Cache** can clear data from a selected recent period or clear everything.

### Linux locations

XDG directory overrides are respected.

| Data | Default location |
| --- | --- |
| Settings, sources, library, and queue | <code>~/.local/share/rs-music/state.json</code> |
| Search history | <code>~/.local/share/rs-music/search-history.json</code> |
| Saved audio and lyrics | <code>~/Music/rs-music/</code> |
| Audio cache | <code>~/.cache/rs-music/audio/</code> |
| LX initialization cache | <code>~/.cache/rs-music/lx-init-v1/</code> |
| Music hall cache | <code>~/.cache/rs-music/discovery-v1/</code> |

## 🧰 Troubleshooting

Logs are written to standard error. Network failures include the operation, destination host, and available causes while hiding request paths, query parameters, and credentials.

~~~sh
RUST_LOG=warn,rs_music_gui=debug,rs_music_core=debug cargo run 2>rs-music.log
~~~

## 🛠 Development

The [module and maintenance guide](docs/architecture.md) maps the codebase and documents online playback and snapshot compatibility.

| Crate | Responsibility |
| --- | --- |
| <code>rs-music-core</code> | Platform catalogs, LX scripts, audio requests, and lyric parsing. |
| <code>rs-music-gui</code> | Native UI, playback, pages, and lyric synchronization. |
| <code>rs-music-storage</code> | Settings, history, caching, and downloaded audio or lyrics. |

~~~sh
cargo fmt --all -- --check
cargo test --workspace
cargo build --workspace
~~~

Planned work includes custom playlists and word-by-word lyrics.

## 📄 License

rs-music is available under the [GNU General Public License, version 3](LICENSE), or any later version published by the Free Software Foundation (<code>GPL-3.0-or-later</code>). Third-party dependencies and imported music source scripts remain subject to their respective licenses.

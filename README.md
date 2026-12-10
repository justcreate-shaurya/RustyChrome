<div align="center">
  <img src="assets/logo-512.png" width="108" alt="RustyChrome logo">
  <h1>RustyChrome</h1>
  <p>
    <strong>A lean, privacy-first Windows browser in Rust.</strong><br>
    Chrome muscle memory over native Win32 + WebView2 — zero telemetry, zero Electron, zero bloat.
  </p>
  <p>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3b82f6.svg?style=flat-square" alt="MIT License"></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6?style=flat-square" alt="Windows 10/11">
    <img src="https://img.shields.io/badge/rust-Win32%20%2B%20WebView2-f97316?style=flat-square" alt="Rust + WebView2">
  </p>
  <br>
  <img src="docs/screenshot-windows.png" alt="RustyChrome on Windows 11" width="900">
</div>

---

## Why RustyChrome?

Most browsers force a trade-off between **heavy Chromium forks** packed with telemetry and sync daemons, or **barebones WebView wrappers** that lack real tabs, privacy controls, and keyboard ergonomics.

RustyChrome keeps the shell ruthlessly small:
- **Native Win32 + WebView2** — no React, no Node, no bundler pipeline, no background updater services.
- **Fast & quiet** — sub-second startup and near-0% idle CPU.
- **Hardened by default** — boots into an isolated Private Session with strict navigation gating and anti-fingerprinting mitigations.

---

## Security & Privacy Architecture

| Layer | How it works |
| :--- | :--- |
| **UI Isolation** | The browser chrome (`https://rustchrome.internal/chrome.html`) is locked to its own origin and talks to Rust strictly over a one-way typed JSON bridge. |
| **Navigation Gate** | Content tabs validate every navigation via `rc_core::is_allowed_navigation` and sanitize imported bookmark schemes (`javascript:`, `data:`, `place:` blocked). |
| **Private Session (Default)** | Uses an isolated per-process temp `UserDataFolder` (`%TEMP%\rustchrome-private-<pid>-<ts>`), sweeps stale crash folders (skipping live PIDs), and cleans up on exit. |
| **Standard Session (Opt-in)** | Persists cookies, logins, and site state in `%LOCALAPPDATA%\RustChrome\UserData` across restarts. |
| **Anti-Fingerprinting** | Per-session salted canvas noise, UTC clock alignment, WebGL/WebRTC coercion (or strict removal), and deny-by-default permissions. *(Reduces uniqueness; not Tor.)* |
| **Safe Downloads** | Saves directly to `Downloads` with path-traversal and Windows reserved-name sanitization plus automatic collision renaming. |

---

## Features & Roadmap

### Shipped
- **Familiar Chrome-style shell:** Tab strip, pill omnibox, bookmarks bar, per-tab zoom (`Ctrl` + `+`/`-`/`0`), find-in-page (`Ctrl+F`), and 6 themes (`Light`, `Dark`, `Graphite`, `Sepia`, `Midnight`, `Nord`).
- **Bookmarks & Userscripts:** `Ctrl+D` bookmarking, safe Chrome/Firefox bookmark import, and `.js` userscript injection from `%LOCALAPPDATA%\RustChrome\extensions`.

### On the Roadmap
- **Slice 2 — Daily Driver:** Native `adblock-rust` network-layer ad/tracker blocker, per-mode privacy profiles, keyword bangs (`gh `, `yt `, `w `, `g `) + fuzzy omnibox, and a downloads toolbar popover.
- **Slice 3 — Windows 11 Polish:** Native Mica/rounded corners + Snap Layouts (`WM_NCHITTEST`), drag-to-reorder & pinned tabs, `Ctrl+K` Command Palette, and unified themed internal pages.
- **Slice 4 — Native Extension Replacements:** Local phishing/malware URL guard, `WebNowPlaying` bridge (`localhost:8974`), and WASAPI loopback Song-ID.

---

## Build & Test (Windows 10/11)

**Prerequisites:** Rust (MSVC toolchain), Visual Studio C++ Build Tools, and the Microsoft Edge WebView2 Runtime (built into Windows 11 / current Windows 10).

```powershell
# Run unit tests & clippy (Windows workspace packages)
cargo test -p rc-core
cargo test -p rustchrome-win
cargo clippy -p rc-core -p rustchrome-win --all-targets -- -D warnings

# Build and launch release binary
cargo build --release -p rustchrome-win
.\target\release\rustchrome.exe
```

<details>
<summary>Linux (GTK3 + WebKitGTK 4.1) & Environment Switches</summary>

The original GTK3/WebKitGTK shell lives in [`src/main.rs`](src/main.rs) and can be built on Linux with `cargo build --release`.

| Variable | Effect |
| :--- | :--- |
| `RUSTCHROME_START_URL` | Comma-separated startup URLs |
| `RUSTCHROME_HWACCEL` | `never` / `always` / `ondemand` (Linux) |
| `RUSTCHROME_LEAN` | WebKit `DocumentViewer` cache model (Linux) |
| `RUSTCHROME_UI_ZOOM` | Fixed interface zoom at startup |

</details>

---

## Documentation

- [`docs/WINDOWS.md`](docs/WINDOWS.md) — Windows requirements, static CRT build, and limitations
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — Shared `rc-core` and shell architecture
- [`docs/PRIVACY.md`](docs/PRIVACY.md) — Privacy claims and verification status
- [`docs/SECURITY-REVIEW.md`](docs/SECURITY-REVIEW.md) — Threat model and attack surface
- [`SECURITY.md`](SECURITY.md) — Supported versions and vulnerability reporting

**License:** [MIT](LICENSE)

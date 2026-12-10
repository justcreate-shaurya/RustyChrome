<p align="center">
  <img src="assets/logo.svg" width="112" alt="RustyChrome logo">
</p>

<h1 align="center">RustyChrome</h1>

<p align="center">
  <b>A fast, private, Chrome-familiar Windows browser — written in Rust, shipped as a lean native binary.</b><br>
  No telemetry. No accounts. No sync servers. Open source, MIT.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6.svg" alt="Windows">
  <img src="https://img.shields.io/badge/built%20with-Rust-orange" alt="Rust">
</p>

<p align="center">
  <img src="docs/screenshot-windows.png" alt="RustyChrome on Windows 11" width="920">
</p>

---

### The idea

Chrome's interface, without Chrome's appetite for your data.

RustyChrome pairs a familiar browser shell — tabs, omnibox, bookmarks, themes, find-in-page, downloads — with a lean Rust core (`rc-core`) and a native Win32 + Microsoft Edge WebView2 shell (`rustchrome-win`). No React/Electron/Node build pipeline, no background updater daemons, and no telemetry.

---

### What you get

| | |
|---|---|
| **Chrome-grade muscle memory** | Tab strip, pill omnibox, bookmarks bar, profile/session indicator, ⋮ menu. |
| **Real tabs & zoom** | Per-tab zoom (`Ctrl` + `+/-`/`0`), `target="_blank"` opens a tab, reopen closed tabs. |
| **Bookmarks & import** | Star or `Ctrl+D`, bookmarks bar, Chrome/Firefox bookmark import with strict URL scheme filtering. |
| **Find in page** | `Ctrl+F`, live highlighting, `Esc` to dismiss. |
| **Themes** | Light, Dark, Graphite, Sepia, Midnight, and Nord — shared palette across UI and internal pages. |
| **Downloads** | Direct to `Downloads` with traversal/reserved-name sanitization and automatic collision renaming. |
| **Userscripts** | Drop `.js` files into `%LOCALAPPDATA%\RustChrome\extensions` for page-level tweaks. |

---

### Privacy & Security

- **Isolated UI & Content:** The HTML chrome (`rustchrome.internal`) is locked down to its own origin and communicates with Rust over a typed one-way JSON bridge. Content webviews gate every navigation through `rc_core::is_allowed_navigation`.
- **Private Session by default:** Launches with a fresh per-process temporary `UserDataFolder` (`%TEMP%\rustchrome-private-<pid>-<ts>`), sweeps stale temp folders on startup (skipping live PIDs), and cleans up on exit.
- **Standard Session (opt-in):** Persists logins and site state in `%LOCALAPPDATA%\RustChrome\UserData` across restarts.
- **Anti-fingerprinting:** Per-session salted canvas noise, UTC timezone alignment, WebGL/WebRTC coercion or strict disabling, and deny-by-default permissions. *(Reduces uniqueness; not anonymity or Tor.)*
- **Zero telemetry:** No analytics, no crash pings, no update checks.

---

### Build & Run (Windows 10/11)

Requires **Rust (MSVC toolchain)**, **Visual Studio C++ Build Tools**, and the **Microsoft Edge WebView2 Runtime** (pre-installed on Windows 11 and current Windows 10).

```powershell
# Run tests & lints (Windows packages)
cargo test -p rc-core
cargo test -p rustchrome-win
cargo clippy -p rc-core -p rustchrome-win --all-targets -- -D warnings

# Build & run release binary
cargo build --release -p rustchrome-win
.\target\release\rustchrome.exe
```

*(Linux GTK3 + WebKitGTK 4.1 source in [`src/main.rs`](src/main.rs) can also be built with `cargo build --release` on Linux.)*

---

### Documentation

| Document | What it covers |
|---|---|
| [`docs/WINDOWS.md`](docs/WINDOWS.md) | Windows requirements, static CRT build, and limitations |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | How the shells and `rc-core` fit together |
| [`docs/PRIVACY.md`](docs/PRIVACY.md) | Privacy claims and verification status |
| [`docs/SECURITY-REVIEW.md`](docs/SECURITY-REVIEW.md) | Threat model and attack surface |
| [`SECURITY.md`](SECURITY.md) | Supported versions and vulnerability reporting |

**License:** MIT — see [`LICENSE`](LICENSE).

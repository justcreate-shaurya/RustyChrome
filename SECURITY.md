# Security Policy

RustyChrome renders untrusted content from the web over native Win32 + Microsoft Edge WebView2. Security issues in our shell, core logic, or privacy mitigations are taken seriously.

## Scope

### In Scope (RustyChrome Code)
- **UI WebView Isolation** ([`app.rs`](crates/rc-windows/src/app.rs), [`chrome.rs`](crates/rc-windows/src/chrome.rs)): Locking `rustchrome.internal` navigation to its own origin and keeping the JSON bridge one-way and typed.
- **Content Navigation & Scheme Gating** ([`lib.rs`](crates/rc-core/src/lib.rs), [`features.rs`](crates/rc-core/src/features.rs)): Blocking `javascript:`, `data:`, `place:`, and unapproved schemes in the omnibox, content navigation, and bookmark imports.
- **Session Isolation** ([`webview.rs`](crates/rc-windows/src/webview.rs), [`app.rs`](crates/rc-windows/src/app.rs)): Per-process Private Session `UserDataFolder` isolation (`%TEMP%\rustchrome-private-<pid>-<ts>`), live-PID-safe stale folder cleanup, and Standard vs. Private shutdown behavior.
- **Downloads & Storage** ([`downloads.rs`](crates/rc-windows/src/downloads.rs), [`store.rs`](crates/rc-core/src/store.rs)): Path-traversal and reserved-name sanitization, collision-safe naming, and atomic writes inside the data directory.
- **Permissions & Privacy** ([`privacy.rs`](crates/rc-windows/src/privacy.rs), [`rc-core/privacy.rs`](crates/rc-core/src/privacy.rs)): Deny-by-default site permissions and anti-fingerprinting mitigations.

### Out of Scope
- Upstream vulnerabilities in **Microsoft Edge WebView2 / Chromium** or **WebKitGTK** (report upstream; we track runtime updates).
- Site-side vulnerabilities or web-page security.
- Network-level anonymity (RustyChrome does not hide your IP address and is not Tor).
- Local attackers already running with the user's Windows privileges.

## Known Architectural Boundaries
- **Engine Sandbox:** RustyChrome relies on WebView2's built-in multi-process sandbox; the Win32 shell process itself runs at standard user integrity.
- **Userscripts:** `.js` files placed in `%LOCALAPPDATA%\RustChrome\extensions` run at `DocumentStart` with full page privileges.

## Reporting a Vulnerability

Please **do not open a public GitHub issue** for security vulnerabilities.
Use GitHub's private reporting (**Security → Advisories → Report a vulnerability**) and include:
- The commit or build details and Windows version.
- Steps or a minimal proof of concept to reproduce the issue.
- What an attacker gains (e.g., UI bridge escape, scheme bypass, arbitrary file write, or session leak).

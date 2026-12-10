//! WebView2 environment and controller creation.
//!
//! Everything here is explicit about failure: the runtime can be missing, the
//! environment can refuse to start, or a controller can fail to attach to our
//! window. All three are reported as `Err(String)` with the HRESULT, so the UI
//! can say something useful instead of dying.
//!
//! # Unsafe contract
//!
//! WebView2 is COM and apartment-threaded: environments and controllers are
//! created on the UI thread and used only from it. The `ICoreWebView2*` pointers
//! handed back stay valid while the owning controller lives, which is why `App`
//! keeps each controller beside the webview it belongs to.
use std::path::PathBuf;
use std::sync::Mutex;

use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{
    CoreWebView2EnvironmentOptions, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler,
};
use windows::core::{Interface, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

static PRIVATE_DATA_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);

pub struct Created {
    pub controller: ICoreWebView2Controller,
    pub webview: ICoreWebView2,
}

/// Free a CoTaskMem string returned by WebView2 and copy it into a `String`.
pub unsafe fn take(p: PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as *const core::ffi::c_void));
    s
}

/// Version of the installed Evergreen runtime, or `None` when it is missing.
pub fn runtime_version() -> Option<String> {
    unsafe {
        let mut out = PWSTR::null();
        if GetAvailableCoreWebView2BrowserVersionString(PCWSTR::null(), &mut out).is_err() {
            return None;
        }
        if out.is_null() {
            return None;
        }
        let v = take(out);
        if v.is_empty() {
            None
        } else {
            Some(v)
        }
    }
}

/// WebView2 user data folder.
/// Standard Session (`keep_session == true`) uses `%LOCALAPPDATA%\RustChrome\UserData`.
/// Private Session (`keep_session == false`) creates an isolated per-process temp folder.
pub fn user_data_dir(keep_session: bool) -> PathBuf {
    if keep_session {
        let d = rc_core::data_dir().join("UserData");
        let _ = std::fs::create_dir_all(&d);
        return d;
    }

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let d = std::env::temp_dir().join(format!(
        "rustchrome-private-{}-{}",
        std::process::id(),
        nanos
    ));
    let _ = std::fs::create_dir(&d);
    if let Ok(mut slot) = PRIVATE_DATA_DIR.lock() {
        *slot = Some(d.clone());
    }
    d
}

/// Take the active Private Session temp folder path for cleanup on shutdown.
pub fn take_private_data_dir() -> Option<PathBuf> {
    PRIVATE_DATA_DIR.lock().ok().and_then(|mut s| s.take())
}

fn is_process_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    // SAFETY: `OpenProcess` with `PROCESS_QUERY_LIMITED_INFORMATION` is safe for any
    // PID; we check the returned handle for validity and close it immediately.
    unsafe {
        match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            Ok(handle) => {
                let alive = !handle.is_invalid();
                if alive {
                    let _ = CloseHandle(handle);
                }
                alive
            }
            Err(_) => false,
        }
    }
}

/// Remove stale `rustchrome-private-<pid>-<ts>` folders left by crashed Private Sessions.
pub fn sweep_stale_private_dirs() {
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    let my_pid = std::process::id();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some(rest) = name.strip_prefix("rustchrome-private-") else {
            continue;
        };
        let Some((pid_str, _ts)) = rest.split_once('-') else {
            continue;
        };
        let Ok(pid) = pid_str.parse::<u32>() else {
            continue;
        };
        if pid == my_pid || is_process_alive(pid) {
            continue;
        }
        let _ = std::fs::remove_dir_all(&path);
    }
}

pub fn create_environment(keep_session: bool) -> Result<ICoreWebView2Environment, String> {
    sweep_stale_private_dirs();
    unsafe {
        let folder = HSTRING::from(user_data_dir(keep_session).to_string_lossy().to_string());
        let options = CoreWebView2EnvironmentOptions::default();
        // Strip Edge-only chrome we do not implement and never show.
        options.set_additional_browser_arguments(String::from(
            "--disable-features=msEdgeSidebarV2,msEdgeShoppingAssistant,msFeedback,msEdgeCollections,UserAgentClientHint --accept-lang=en-US,en --dns-prefetch-disable --no-pings --force-webrtc-ip-handling-policy=disable_non_proxied_udp",
        ));
        // Tracking prevention is on by default in this crate; make it explicit.
        options.set_enable_tracking_prevention(true);
        let base: ICoreWebView2EnvironmentOptions = options.into();

        let (tx, rx) = std::sync::mpsc::channel();
        let handler =
            CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |hr, env| {
                let res = match (hr, env) {
                    (Ok(()), Some(e)) => Ok(e),
                    (Err(e), _) => Err(format!("WebView2 environment failed: {e}")),
                    _ => Err("WebView2 returned no environment".to_string()),
                };
                let _ = tx.send(res);
                Ok(())
            }));

        CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &folder, &base, &handler)
            .map_err(|e| format!("CreateCoreWebView2EnvironmentWithOptions: {e}"))?;

        match webview2_com::wait_with_pump(rx) {
            Ok(res) => res,
            Err(e) => Err(format!("environment creation did not complete: {e}")),
        }
    }
}

/// Create a controller + webview asynchronously.
///
/// Returns `Err` only for failures that happen before the async request is
/// issued; everything later is delivered to `on_ready`.
/// `RasterizationScale` only exists from `ICoreWebView2Controller3` onwards;
/// on older runtimes the controller simply renders at 1.0.
pub fn set_rasterization(ctrl: &ICoreWebView2Controller, scale: f64) {
    unsafe {
        if let Ok(c3) = ctrl.cast::<ICoreWebView2Controller3>() {
            let _ = c3.SetRasterizationScale(scale);
        }
    }
}

pub fn create_controller(
    env: &ICoreWebView2Environment,
    hwnd: HWND,
    in_private: bool,
    on_ready: impl Fn(Result<Created, String>) + 'static,
) -> Result<(), String> {
    unsafe {
        let env10 = env
            .cast::<ICoreWebView2Environment10>()
            .map_err(|e| format!("WebView2 runtime is too old for per-tab profiles: {e}"))?;
        let options = env10
            .CreateCoreWebView2ControllerOptions()
            .map_err(|e| format!("controller options: {e}"))?;
        options
            .SetIsInPrivateModeEnabled(in_private)
            .map_err(|e| format!("in-private mode: {e}"))?;

        let handler =
            CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |hr, ctrl| {
                let res = match (hr, ctrl) {
                    (Ok(()), Some(c)) => match c.CoreWebView2() {
                        Ok(wv) => Ok(Created {
                            controller: c,
                            webview: wv,
                        }),
                        Err(e) => Err(format!("CoreWebView2: {e}")),
                    },
                    (Err(e), _) => Err(format!("CreateCoreWebView2Controller: {e}")),
                    _ => Err("WebView2 returned no controller".to_string()),
                };
                on_ready(res);
                Ok(())
            }));

        env10
            .CreateCoreWebView2ControllerWithOptions(hwnd, &options, &handler)
            .map_err(|e| format!("CreateCoreWebView2ControllerWithOptions: {e}"))
    }
}

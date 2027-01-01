//! A native HWND can outlive the WebView2 process that draws its contents.
//! Keep the tray and Rust state alive and replace only the failed editor.
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use webview2_com::{
    Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PROCESS_FAILED_KIND as Kind,
        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED as BROWSER_EXIT,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED as RENDER_EXIT,
    },
    ProcessFailedEventHandler,
};

#[derive(Default)]
struct Repair {
    generation: u64,
    last_attempt: Option<Instant>,
    failed: bool,
}

struct Editor {
    label: Mutex<String>,
    // Only background workers take this lock. Creating a window needs the UI thread.
    repair: Mutex<Repair>,
}

pub fn setup(app: &tauri::App) {
    app.manage(Editor {
        label: Mutex::new("main".into()),
        repair: Mutex::default(),
    });
    if let Some(window) = current(app.handle()) {
        watch(&window);
    }
}

pub fn current(app: &AppHandle) -> Option<WebviewWindow> {
    let label = app.try_state::<Editor>()?.label.lock().ok()?.clone();
    app.get_webview_window(&label)
}

fn lost_document(kind: Kind) -> bool {
    matches!(kind, BROWSER_EXIT | RENDER_EXIT)
}

pub fn watch(window: &WebviewWindow) {
    let app = window.app_handle().clone();
    let label = window.label().to_owned();
    if label != "capture" {
        let target = window.clone();
        window.on_window_event(move |event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                if target.app_handle().tray_by_id("privacybro").is_some() && target.hide().is_ok() {
                    api.prevent_close();
                }
            }
            WindowEvent::Focused(true) => {
                // Also handle a missed notification when the window was hidden.
                let handle = target.app_handle().clone();
                tauri::async_runtime::spawn_blocking(move || {
                    let _ = healthy(&handle);
                });
            }
            _ => {}
        });
    }
    // WebView2 owns the handler until the controller closes. Do not capture
    // the COM object or create windows inside a WebView2 event callback.
    let _ = window.with_webview(move |view| unsafe {
        let Ok(core) = view.controller().CoreWebView2() else {
            return;
        };
        let handler = ProcessFailedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut kind = Kind::default();
                args.ProcessFailedKind(&mut kind)?;
                if lost_document(kind) {
                    let app = app.clone();
                    let label = label.clone();
                    if label == "capture" {
                        // A dead overlay must not block the next shortcut.
                        if let Some(dead) = app.get_webview_window(&label) {
                            tauri::async_runtime::spawn_blocking(move || {
                                let _ = dead.destroy();
                            });
                        }
                    } else {
                        tauri::async_runtime::spawn_blocking(move || {
                            let _ = repair(&app, Some(&label));
                        });
                    }
                }
            }
            Ok(())
        }));
        let mut token = 0;
        let _ = core.add_ProcessFailed(&handler, &mut token);
    });
}

// A closed WebView2 controller can still return a cached URL. Check whether
// it accepts a no-op, without waiting for JS to run or reading any content.
pub(crate) fn disconnected(window: &WebviewWindow) -> bool {
    let (tx, rx) = std::sync::mpsc::channel();
    let _ = window.with_webview(move |view| unsafe {
        let script = webview2_com::CoTaskMemPWSTR::from("void 0");
        let result = view
            .controller()
            .CoreWebView2()
            .and_then(|core| core.ExecuteScript(*script.as_ref().as_pcwstr(), None));
        use windows_sys::Win32::Foundation::{
            ERROR_INVALID_STATE, RO_E_CLOSED, RPC_E_DISCONNECTED,
        };
        const INVALID_STATE: i32 = (0x8007_0000 | ERROR_INVALID_STATE) as i32;
        let closed = result.is_err_and(|error| {
            matches!(
                error.code().0,
                INVALID_STATE | RO_E_CLOSED | RPC_E_DISCONNECTED
            )
        });
        let _ = tx.send(closed);
    });
    // A slow event loop alone is never proof that the document was lost.
    rx.recv_timeout(Duration::from_secs(1)).unwrap_or(false)
}

// Called from workers only.
// Never treat a slow JS response or an open confirmation as a crash.
pub fn healthy(app: &AppHandle) -> Option<WebviewWindow> {
    repair(app, None)
}

fn repair(app: &AppHandle, failed_label: Option<&str>) -> Option<WebviewWindow> {
    let state = app.try_state::<Editor>()?;
    let mut repair = state.repair.lock().ok()?;
    let old = current(app)?;
    if let Some(label) = failed_label {
        if old.label() != label {
            return Some(old); // late event from a retired controller
        }
    } else if !repair.failed && !disconnected(&old) {
        return Some(old);
    }
    repair.failed = true;
    // Stop a repeated crash from spawning an unlimited chain of windows.
    // The next explicit open can retry after the cooldown.
    if repair
        .last_attempt
        .is_some_and(|t| t.elapsed() < Duration::from_secs(3))
    {
        return None;
    }
    repair.last_attempt = Some(Instant::now());
    repair.generation += 1;
    let mut config = app.config().app.windows.first()?.clone();
    config.label = format!("editor-{}", repair.generation);
    // Build before retiring the last window so Tauri never exits mid-repair.
    let fresh = WebviewWindowBuilder::from_config(app, &config)
        .ok()?
        .visible(false)
        .focused(false)
        .build()
        .ok()?;
    watch(&fresh);
    *state.label.lock().ok()? = config.label;
    repair.failed = false;
    if old.is_visible().unwrap_or(false) && !old.is_minimized().unwrap_or(false) {
        if old.is_maximized().unwrap_or(false) {
            let _ = fresh.maximize();
        }
        let _ = fresh.show();
        if old.is_focused().unwrap_or(false) {
            let _ = fresh.set_focus();
        }
    }
    let _ = old.destroy();
    Some(fresh)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transient_webview_failures_keep_the_document() {
        use webview2_com::Microsoft::Web::WebView2::Win32::*;
        assert!(lost_document(BROWSER_EXIT));
        assert!(lost_document(RENDER_EXIT));
        assert!(!lost_document(
            COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE
        ));
        assert!(!lost_document(
            COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED
        ));
        assert!(!lost_document(
            COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED
        ));
    }
}

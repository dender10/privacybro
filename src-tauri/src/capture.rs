//! Session state for the Windows tray and the temporary region picker.
use crate::{recovery, screen};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering},
        Mutex,
    },
};
use tauri::{
    ipc::{Request, Response},
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, PhysicalPosition, PhysicalSize, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
};

type Result<T> = std::result::Result<T, &'static str>;
type Selection = tauri::async_runtime::Receiver<Result<Option<Vec<u8>>>>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Workflow {
    Automatic,
    #[default]
    QuickReview,
    Manual,
}

#[derive(Serialize)]
pub struct Preferences {
    mode: Workflow,
    shortcut: Option<&'static str>,
    uk: bool,
}

pub struct Capture {
    path: Option<PathBuf>,
    mode: Mutex<Workflow>,
    shortcut: Option<&'static str>,
    uk: AtomicBool,
    opening: AtomicBool,
    previous: AtomicIsize,
    // A one-shot handoff to the editor. Never place the source on the clipboard.
    sequence: AtomicU32,
    edit: Mutex<Option<Transfer>>,
    pending: Mutex<Option<Selection>>,
}

fn show_main(app: &AppHandle) -> Result<WebviewWindow> {
    let window = recovery::healthy(app).ok_or("window")?;
    #[cfg(test)]
    if !app.config().app.windows[0].visible {
        return Ok(window);
    }
    window.unminimize().map_err(|_| "window")?;
    window.show().map_err(|_| "window")?;
    window.set_focus().map_err(|_| "window")?;
    Ok(window)
}

fn open_main(app: &AppHandle, event: Option<&'static str>) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let (Ok(main), Some(event)) = (show_main(&app), event) {
            let _ = main.eval(format!("window.dispatchEvent(new Event('{event}'))"));
        }
    });
}

pub(crate) fn activate(app: &AppHandle, confirm: bool) {
    if let Some(view) = app.get_webview_window("capture") {
        if confirm {
            let _ = view.eval("window.dispatchEvent(new Event('confirm-capture'))");
        } else if view.is_visible().unwrap_or(false) {
            let _ = view.set_focus();
        }
        return;
    }
    let Some(state) = app.try_state::<Capture>() else {
        return;
    };
    if state.opening.swap(true, Ordering::AcqRel) {
        return;
    }
    if let Some(main) = recovery::current(app) {
        if main.is_focused().unwrap_or(false) {
            let _ = main.hide();
        }
    }
    state
        .previous
        .store(screen::foreground(), Ordering::Release);
    // The native picker and the hidden preview start independently. The
    // WebView gets a single crop or cancellation, never the desktop frame.
    let (sender, receiver) = tauri::async_runtime::channel(1);
    if std::thread::Builder::new()
        .name("region-picker".into())
        .spawn(move || {
            let _ = sender.blocking_send(crate::picker::select());
        })
        .is_err()
    {
        state.opening.store(false, Ordering::Release);
        open_main(app, Some("capture-error"));
        return;
    }
    *state.pending.lock().unwrap() = Some(receiver);
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Capture>();
        let window =
            WebviewWindowBuilder::new(&app, "capture", WebviewUrl::App("index.html".into()))
                .initialization_script("window.__privacyCapture = true")
                .title("PrivacyBro")
                .decorations(false)
                .transparent(true)
                .shadow(false)
                .skip_taskbar(true)
                .always_on_top(true)
                .resizable(false)
                .focused(false)
                .visible(false)
                .build();
        if let Ok(window) = window {
            recovery::watch(&window);
            let handle = app.clone();
            window.on_window_event(move |event| {
                if matches!(event, WindowEvent::Destroyed) {
                    handle.state::<Capture>().pending.lock().unwrap().take();
                }
            });
        } else {
            state.pending.lock().unwrap().take();
            if let Ok(main) = show_main(&app) {
                let _ = main.eval("window.dispatchEvent(new Event('capture-error'))");
            }
        }
        state.opening.store(false, Ordering::Release);
    });
}

pub fn setup(app: &tauri::App) -> tauri::Result<()> {
    let path = app
        .path()
        .app_config_dir()
        .ok()
        .map(|p| p.join("capture-mode.json"));
    setup_with_path(app, path)
}

pub(crate) fn setup_with_path(app: &tauri::App, path: Option<PathBuf>) -> tauri::Result<()> {
    recovery::setup(app);
    let handle = app.handle().clone();
    let shortcut = screen::register(move || activate(&handle, true));
    let mode = path
        .as_ref()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    app.manage(Capture {
        path,
        mode: Mutex::new(mode),
        shortcut,
        uk: AtomicBool::new(false),
        opening: AtomicBool::new(false),
        previous: AtomicIsize::new(0),
        sequence: AtomicU32::new(1),
        edit: Mutex::new(None),
        pending: Mutex::new(None),
    });
    let label = shortcut
        .map(|s| format!("Capture region    {s}"))
        .unwrap_or_else(|| "Capture region".into());
    let capture = MenuItem::with_id(app, "capture", label, true, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", "Open PrivacyBro", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "workflow", "Capture settings", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit PrivacyBro", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&capture, &open, &settings, &quit])?;
    let Some(icon) = app.default_window_icon() else {
        return Ok(());
    };
    TrayIconBuilder::with_id("privacybro")
        .icon(icon.clone())
        .tooltip("PrivacyBro")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                open_main(tray.app_handle(), None);
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "capture" => activate(app, false),
            "open" => open_main(app, None),
            "workflow" => open_main(app, Some("capture-settings")),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

#[tauri::command]
pub fn capture_preferences(state: State<'_, Capture>, uk: Option<bool>) -> Result<Preferences> {
    if let Some(uk) = uk {
        state.uk.store(uk, Ordering::Release);
    }
    Ok(Preferences {
        mode: *state.mode.lock().map_err(|_| "mode")?,
        shortcut: state.shortcut,
        uk: state.uk.load(Ordering::Acquire),
    })
}

#[tauri::command]
pub fn set_workflow(state: State<'_, Capture>, mode: Workflow) -> Result<()> {
    let mut current = state.mode.lock().map_err(|_| "mode")?;
    let path = state.path.as_ref().ok_or("settings")?;
    crate::engines::persist(path, mode).map_err(|_| "settings")?;
    *current = mode;
    Ok(())
}

#[tauri::command]
pub fn start_capture(app: AppHandle) {
    activate(&app, false);
}

fn picker(window: &WebviewWindow) -> Result<()> {
    if window.label() == "capture" {
        Ok(())
    } else {
        Err("window")
    }
}

fn place(window: &WebviewWindow, x: i32, y: i32, w: u32, h: u32) -> Result<()> {
    window
        .set_position(PhysicalPosition::new(x, y))
        .map_err(|_| "window")?;
    window
        .set_size(PhysicalSize::new(w, h))
        .map_err(|_| "window")?;
    window.show().map_err(|_| "window")?;
    window.set_focus().map_err(|_| "window")
}

#[tauri::command]
pub async fn capture_region(window: WebviewWindow, state: State<'_, Capture>) -> Result<Response> {
    picker(&window)?;
    let mut result = state
        .pending
        .lock()
        .map_err(|_| "busy")?
        .take()
        .ok_or("empty")?;
    let png = result.recv().await.ok_or("capture")??.ok_or("cancelled")?;
    Ok(Response::new(png))
}

#[tauri::command]
pub async fn show_preview(window: WebviewWindow) -> Result<()> {
    picker(&window)?;
    let cursor = window.cursor_position().map_err(|_| "window")?;
    let monitor = window
        .monitor_from_point(cursor.x, cursor.y)
        .map_err(|_| "window")?
        .or_else(|| window.primary_monitor().ok().flatten())
        .ok_or("window")?;
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    let w = ((428. * scale) as u32).min(area.size.width);
    let h = ((374. * scale) as u32).min(area.size.height);
    let pad = (16. * scale) as u32;
    place(
        &window,
        area.position.x + (area.size.width - w).saturating_sub(pad) as i32,
        area.position.y + (area.size.height - h).saturating_sub(pad) as i32,
        w,
        h,
    )
}

#[tauri::command]
pub async fn finish_capture(
    window: WebviewWindow,
    state: State<'_, Capture>,
    copied: bool,
) -> Result<()> {
    picker(&window)?;
    if let Ok(hwnd) = window.hwnd() {
        screen::return_focus(hwnd.0 as isize, state.previous.load(Ordering::Acquire));
    }
    if copied {
        // Leave the confirmation visible briefly while the user can already paste.
        tauri::async_runtime::spawn_blocking(|| {
            std::thread::sleep(std::time::Duration::from_millis(550))
        })
        .await
        .map_err(|_| "window")?;
    }
    window.destroy().map_err(|_| "window")
}

struct Transfer {
    id: u32,
    data: Option<Vec<u8>>,
    response: std::sync::mpsc::SyncSender<bool>,
}

#[tauri::command]
pub async fn edit_capture(window: WebviewWindow, request: Request<'_>) -> Result<()> {
    picker(&window)?;
    let data = crate::payload(&request)?;
    let app = window.app_handle().clone();
    tauri::async_runtime::spawn_blocking(move || handoff(&app, data))
        .await
        .map_err(|_| "window")?
}

fn handoff(app: &AppHandle, data: Vec<u8>) -> Result<()> {
    use std::{sync::mpsc, time::Duration};
    let state = app.state::<Capture>();
    let main = show_main(app)?;
    let (response, receiver) = mpsc::sync_channel(1);
    let id = state.sequence.fetch_add(1, Ordering::Relaxed);
    {
        let mut slot = state.edit.lock().map_err(|_| "busy")?;
        if slot.is_some() {
            return Err("busy");
        }
        *slot = Some(Transfer {
            id,
            data: Some(data),
            response,
        });
    }
    // eval queues JavaScript even if the listener hasn't loaded yet. Only
    // retry the notification, never the bytes, and wait off the UI thread.
    let event = format!("window.dispatchEvent(new CustomEvent('edit-capture',{{detail:{id}}}))");
    let result = (|| {
        for _ in 0..50 {
            let waiting = state
                .edit
                .lock()
                .map_err(|_| "busy")?
                .as_ref()
                .is_some_and(|t| t.data.is_some());
            if waiting {
                main.eval(&event).map_err(|_| "window")?;
            }
            match receiver.recv_timeout(Duration::from_millis(200)) {
                Ok(true) => return Ok(()),
                Ok(false) => return Err("declined"),
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
        Err("window")
    })();
    state.edit.lock().map_err(|_| "busy")?.take();
    result
}

fn editor(window: &WebviewWindow) -> Result<()> {
    if recovery::current(window.app_handle()).is_some_and(|w| w.label() == window.label()) {
        Ok(())
    } else {
        Err("window")
    }
}

#[tauri::command]
pub fn take_capture(window: WebviewWindow, state: State<'_, Capture>, id: u32) -> Result<Response> {
    editor(&window)?;
    state
        .edit
        .lock()
        .map_err(|_| "busy")?
        .as_mut()
        .filter(|t| t.id == id)
        .and_then(|t| t.data.take())
        .map(Response::new)
        .ok_or("empty")
}

#[tauri::command]
pub fn accept_capture(
    window: WebviewWindow,
    state: State<'_, Capture>,
    id: u32,
    accepted: bool,
) -> Result<()> {
    editor(&window)?;
    let slot = state.edit.lock().map_err(|_| "busy")?;
    let transfer = slot
        .as_ref()
        .filter(|t| t.id == id && t.data.is_none())
        .ok_or("empty")?;
    transfer.response.try_send(accepted).map_err(|_| "empty")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workflow_defaults_and_round_trips() {
        assert_eq!(Workflow::default(), Workflow::QuickReview);
        for mode in [Workflow::Automatic, Workflow::QuickReview, Workflow::Manual] {
            assert_eq!(
                serde_json::from_slice::<Workflow>(&serde_json::to_vec(&mode).unwrap()).unwrap(),
                mode
            );
        }
    }
}

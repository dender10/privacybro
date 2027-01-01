//! Test-only WebView2 entry point. No system clipboard or save dialog is involved.
use super::*;
use std::time::Duration;

// Exercise the real text detector and webview without touching the OS clipboard.
#[tauri::command]
fn paste_text() -> &'static str {
    "📨 Пошта: ada@example.org.\r\nOrder ID: 012345678\nІПН: 0675550111"
}

#[tauri::command]
fn copy_text(text: String) -> Result<(), &'static str> {
    if text == "📨 Пошта: ████.\r\nOrder ID: 012345678\nІПН: ████" {
        Ok(())
    } else {
        Err("incorrect_preview")
    }
}

#[tauri::command]
fn finish(app: tauri::AppHandle, success: bool, emails: usize, phones: usize) {
    println!("Native sample: {emails} email boxes, {phones} phone boxes");
    app.exit(if success { 0 } else { 1 });
}

#[test]
fn native_sample() {
    let mut context = tauri::generate_context!();
    context.config_mut().app.windows[0].visible = false;
    let settings = std::env::temp_dir().join(format!("privacybro-ui-{}.json", std::process::id()));
    let app = tauri::Builder::default()
        .any_thread()
        .manage(profiles::Profiles::open(Some(settings.with_extension("dpapi"))))
        .manage(Arc::new(Engines::new(Some(settings.clone()))))
        .invoke_handler(tauri::generate_handler![
            profiles::get_profile,
            profiles::save_profile,
            profiles::delete_profile,
            engines::engine_mode,
            engines::set_engine_mode,
            scan,
            text_commands::scan_text,
            paste_text,
            copy_text,
            finish
        ])
        .on_page_load(|view, payload| {
            if payload.event() == tauri::webview::PageLoadEvent::Finished {
                view.eval(r#"
                  (async () => {
                    const find = s => document.querySelector(s)
                    find('#languages [lang=en]').click()
                    const api = window.__TAURI_INTERNALS__
                    const profile = await api.invoke('get_profile')
                    if (profile.generalNames) throw new Error('Unexpected default')
                    const formReady = async () => {
                      find('#profileSettings').click()
                      for(let i=0;i<200 && find('#saveProfile').disabled;i++) await new Promise(r=>setTimeout(r,25))
                    }
                    await formReady()
                    const addresses=find('#profileForm textarea[name=addresses]')
                    const custom=find('#profileForm textarea[name=custom]')
                    addresses.value='15 Cedar Lane\n8 Oak Terrace'
                    custom.value='alpine'
                    find('#profileForm input[name=generalNames]').checked=true
                    find('#saveProfile').click()
                    for(let i=0;i<200 && find('#profileDialog').open;i++) await new Promise(r=>setTimeout(r,25))
                    await formReady()
                    const profileOK=addresses.value==='15 Cedar Lane\n8 Oak Terrace' && custom.value==='alpine'
                    find('#cancelProfile').click()
                    if(!profileOK) return api.invoke('finish',{success:false,emails:0,phones:0})
                    find('#sample').click()
                    while (find('#export').disabled) await new Promise(r=>setTimeout(r,100))
                    const emails = document.querySelectorAll('.row.email').length
                    const phones = document.querySelectorAll('.row.phone').length
                    find('#preview').click()
                    const ctx = find('canvas').getContext('2d')
                    const covered = (x,y) => [...ctx.getImageData(x,y,1,1).data].join() === '17,24,39,255'
                    const names = document.querySelectorAll('.row.name').length
                    const near = find('.row.name input:not(:checked)')
                    const before = names===2 && near && covered(240,165) && !covered(160,540)
                      && emails===2 && phones===1 && covered(395,275) && covered(410,345) && covered(270,496)
                    near?.click()
                    const imageOK = Boolean(before && covered(160,540) && covered(240,165))
                    const wait = async ready => {
                      for (let i=0; i<200 && !ready(); i++) await new Promise(r=>setTimeout(r,25))
                      return ready()
                    }
                    await api.invoke('delete_profile')
                    find('#textMode').click()
                    find('#textPaste').click()
                    await wait(()=>!find('#textScan').disabled)
                    find('#textScan').click()
                    await wait(()=>!find('#showRedacted').hidden)
                    const twoSelected = document.querySelectorAll('#textList input:checked').length === 2
                    find('#showRedacted').click()
                    find('#copyText').click()
                    const copied = await wait(()=>find('#toast').textContent === 'Redacted text copied')
                    find('#engineSettings').click()
                    const balanced = find('#engineDialog').open && find('#engineForm input:checked').value === 'balanced'
                    find('#engineForm input[value=memorySaver]').click()
                    find('#saveMode').click()
                    const saved = await wait(()=>!find('#engineDialog').open)
                    const mode = await window.__TAURI_INTERNALS__.invoke('engine_mode')
                    const success = imageOK && twoSelected && copied && balanced && saved && mode === 'memorySaver'
                    await window.__TAURI_INTERNALS__.invoke('finish',{success,emails,phones})
                  })()
                "#).unwrap();
            }
        })
        .build(context)
        .unwrap();
    let handle = app.handle().clone();
    // A stale AppHandle can terminate unrelated tests after this event loop exits.
    let (finished, done) = std::sync::mpsc::channel();
    let watchdog = std::thread::spawn(move || {
        if matches!(
            done.recv_timeout(Duration::from_secs(75)),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
        ) {
            handle.exit(2);
        }
    });
    let result = app.run_return(|_, _| {});
    let _ = finished.send(());
    watchdog.join().unwrap();
    assert_eq!(result, 0, "WebView2 sample or mask check failed");
    assert!(std::fs::read(&settings).unwrap() == br#""memorySaver""#);
    std::fs::remove_file(settings.with_extension("lock")).unwrap();
    std::fs::remove_file(settings).unwrap();
}

// Run in isolation. Only mode names, counters and timings leave the process.
#[test]
#[ignore = "P053.2 Windows memory probe"]
fn memory_modes() {
    use crate::engines::Mode;
    use std::{process::Command, time::Instant};
    let mut context = tauri::generate_context!();
    context.config_mut().app.windows[0].visible = false;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let settings = root.join(".checks/p052/probe-mode.json");
    std::fs::write(&settings, br#""memorySaver""#).unwrap();
    let engines = Arc::new(Engines::start(Some(settings), Duration::from_secs(8)));
    let app = tauri::Builder::default()
        .any_thread()
        .manage(engines.clone())
        .invoke_handler(tauri::generate_handler![engines::engine_mode])
        .build(context)
        .unwrap();
    let handle = app.handle().clone();
    let test = std::thread::spawn(move || {
        let output = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let snapshot = || {
                use std::os::windows::process::CommandExt;
                let result = Command::new("powershell.exe")
                    .creation_flags(0x08000000)
                    .args(["-NoProfile", "-File"])
                    .arg(root.join("scripts/p0532_memory.ps1"))
                    .arg(std::process::id().to_string())
                    .output()
                    .unwrap();
                assert!(result.status.success());
                serde_json::from_slice::<serde_json::Value>(&result.stdout).unwrap()
            };
            let mut results = Vec::new();
            let png = std::fs::read(root.join("PrivacyBro-Frontier/01.png")).unwrap();
            let text = std::fs::read_to_string(root.join("PrivacyBro-Text-P041/001.txt")).unwrap();
            std::thread::sleep(Duration::from_secs(4));
            for mode in [Mode::MemorySaver, Mode::Performance, Mode::Balanced] {
                let t = Instant::now();
                engines.set(mode).unwrap();
                if mode != Mode::MemorySaver {
                    engines.wait_ready();
                }
                let ready = t.elapsed().as_secs_f64();
                results.push(serde_json::json!({"mode":mode,"phase":"ready","seconds":ready,"memory":snapshot()}));
                for phase in ["text", "image"] {
                    engines.scan(|workers| {
                        let t=Instant::now();
                        if phase=="image" {
                            let scan=workers.image.scan(png.clone()).unwrap();
                            assert_eq!(scan.ner,"model");
                            assert!(!scan.masks.is_empty());
                        } else {
                            let (hits,failed)=workers.text.scan(&text);
                            assert!(!failed && !hits.is_empty() && workers.text.loaded());
                        }
                        let seconds = t.elapsed().as_secs_f64();
                        results.push(serde_json::json!({"mode":mode,"phase":phase,"seconds":seconds,"memory":snapshot()}));
                    });
                }
                if mode == Mode::Balanced {
                    std::thread::sleep(Duration::from_secs(9));
                }
                results.push(serde_json::json!({"mode":mode,"phase":"idle","memory":snapshot()}));
                engines.set(Mode::MemorySaver).unwrap();
            }
            std::fs::write(
                root.join(".checks/p052/modes.json"),
                serde_json::to_vec_pretty(&results).unwrap(),
            )
            .unwrap();
        }));
        handle.exit(if output.is_ok() { 0 } else { 1 });
    });
    assert_eq!(app.run_return(|_, _| {}), 0);
    test.join().unwrap();
}

// Run separately because WebView2 owns the Windows event loop.
#[cfg(windows)]
mod capture_flow {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use tauri::WebviewWindow;

    #[tauri::command]
    fn show_preview(window: WebviewWindow) {
        window
            .set_size(tauri::PhysicalSize::new(428u32, 374u32))
            .unwrap();
    }

    #[tauri::command]
    fn scan(request: Request<'_>) -> Result<serde_json::Value, &'static str> {
        payload(&request)?;
        Ok(
            serde_json::json!({"masks":[{"tier":"high","kind":"email","x":10,"y":10,"right":80,"bottom":60}],"ner":"model"}),
        )
    }

    #[tauri::command]
    fn copy_image(
        request: Request<'_>,
        flag: tauri::State<'_, AtomicBool>,
    ) -> Result<(), &'static str> {
        let bytes = payload(&request)?;
        let img = image::load_from_memory(&bytes).unwrap().into_rgba8();
        assert_eq!(img.get_pixel(15, 15).0, [17, 24, 39, 255]);
        assert_eq!(img.get_pixel(120, 15).0, [255; 4]);
        assert!(!flag.swap(true, Ordering::SeqCst));
        Ok(())
    }

    fn eventually(mut ready: impl FnMut() -> bool, message: &str) {
        for _ in 0..160 {
            if ready() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        panic!("{message}");
    }

    fn check(window: &WebviewWindow, script: &'static str) -> bool {
        let (tx, rx) = std::sync::mpsc::channel();
        window
            .eval_with_callback(script, move |v| {
                let _ = tx.send(v);
            })
            .is_ok()
            && rx
                .recv_timeout(Duration::from_secs(1))
                .is_ok_and(|v| v == "true")
    }

    #[test]
    #[ignore = "isolated WebView2 controller and preview recovery"]
    fn recover_editor() {
        let mut context = tauri::generate_context!();
        context.config_mut().identifier = format!("app.privacybro.recovery{}", std::process::id());
        context.config_mut().app.windows[0].visible = false;
        let app = tauri::Builder::default()
            .any_thread()
            .setup(|app| capture::setup_with_path(app, None).map_err(Into::into))
            .invoke_handler(tauri::generate_handler![
                capture::capture_preferences,
                capture::finish_capture,
                capture::capture_region,
                capture::edit_capture,
                capture::take_capture,
                capture::accept_capture,
                show_preview,
                scan
            ])
            .build(context)
            .unwrap();
        let handle = app.handle().clone();
        let test = std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                eventually(
                    || {
                        recovery::current(&handle).is_some()
                            && handle.tray_by_id("privacybro").is_some()
                    },
                    "editor not initialized",
                );
                let old = recovery::healthy(&handle).unwrap();
                assert_eq!(old.label(), "main");
                let ready = "!!document.querySelector('#captureRegion:not([hidden])')";
                eventually(|| check(&old, ready), "editor did not start");
                if std::env::var_os("PRIVACYBRO_TEST_EXTERNAL_EXIT").is_some() {
                    // A separate test harness may close only this isolated test browser.
                    println!(
                        "Waiting for isolated WebView2 exit on test host {}",
                        std::process::id()
                    );
                    eventually(
                        || handle.get_webview_window("main").is_none(),
                        "process failure was not handled",
                    );
                } else {
                    // Leave the native host alive but disconnect its WebView.
                    let (tx, rx) = std::sync::mpsc::channel();
                    old.with_webview(move |view| {
                        let _ = tx.send(unsafe { view.controller().Close() }.is_ok());
                    })
                    .unwrap();
                    assert!(rx.recv_timeout(Duration::from_secs(3)).unwrap());
                    assert!(
                        recovery::disconnected(&old),
                        "stale native host must fail the probe"
                    );
                }
                capture::start_capture(handle.clone());
                eventually(
                    || {
                        if let Some(preview) = handle.get_webview_window("capture") {
                            return check(&preview, "!!document.querySelector('#editRegion:enabled') && (document.querySelector('#editRegion').click(), true)");
                        }
                        false
                    },
                    "test preview never became editable",
                );
                eventually(
                    || handle.get_webview_window("capture").is_none(),
                    "editor did not accept preview",
                );
                let new = recovery::current(&handle).unwrap();
                assert_ne!(new.label(), old.label());
                assert!(!new.is_visible().unwrap());
                eventually(
                    || {
                        check(&new, "!!document.querySelector('#editor:not([hidden]) .row.email') && !document.querySelector('#export').disabled")
                    },
                    "capture did not reach replacement editor",
                );
                // Drop all notifications for one transfer. The preview must
                // stay usable and the next attempt must get a fresh slot.
                assert!(check(&new, "window.confirm = () => !!window.allowEdit; window.dispatchOriginal=window.dispatchEvent; window.dispatchEvent=e=>e.type==='edit-capture' ? false : window.dispatchOriginal(e); true"));
                capture::start_capture(handle.clone());
                eventually(
                    || {
                        handle.get_webview_window("capture").is_some_and(|preview|
                    check(&preview, "!!document.querySelector('#copyRegion:enabled') && (document.querySelector('#editRegion').click(), true)"))
                    },
                    "second capture not ready",
                );
                let preview = handle.get_webview_window("capture").unwrap();
                let waiting = std::time::Instant::now();
                eventually(
                    || {
                        check(&preview, "!!document.querySelector('#editRegion:enabled') && !!document.querySelector('#copyRegion:enabled')")
                    },
                    "timeout did not restore preview",
                );
                assert!(waiting.elapsed() >= Duration::from_secs(9));
                assert_eq!(new.label(), recovery::current(&handle).unwrap().label());
                assert!(!recovery::disconnected(&new));
                eventually(
                    || check(&new, "window.dispatchEvent=window.dispatchOriginal; true"),
                    "editor unresponsive after timeout",
                );
                assert!(check(
                    &preview,
                    "document.querySelector('#editRegion').click(); true"
                ));
                eventually(
                    || check(&preview, "!!document.querySelector('#editRegion:enabled')"),
                    "cancel lost preview",
                );
                assert!(check(&new, "window.allowEdit=true; true"));
                assert!(check(
                    &preview,
                    "document.querySelector('#editRegion').click(); true"
                ));
                eventually(
                    || handle.get_webview_window("capture").is_none(),
                    "retry did not complete",
                );
                assert_eq!(recovery::healthy(&handle).unwrap().label(), new.label());
                assert_eq!(handle.webview_windows().len(), 1);
                assert!(handle.tray_by_id("privacybro").is_some());
            }));
            handle.exit(if result.is_ok() { 0 } else { 1 });
        });
        assert_eq!(app.run_return(|_, _| {}), 0);
        test.join().unwrap();
    }

    #[test]
    #[ignore = "isolated Windows tray and WebView2 test"]
    fn tray_and_overlay() {
        let mut context = tauri::generate_context!();
        context.config_mut().app.windows[0].visible = false;
        let app = tauri::Builder::default()
            .any_thread()
            .manage(AtomicBool::new(false))
            .setup(|app| {
                capture::setup_with_path(app, None)?;
                assert!(app.tray_by_id("privacybro").is_some());
                Ok(())
            })
            .invoke_handler(tauri::generate_handler![
                capture::capture_preferences,
                capture::finish_capture,
                capture::start_capture,
                capture::capture_region,
                show_preview,
                scan,
                copy_image
            ])
            .build(context)
            .unwrap();
        let handle = app.handle().clone();
        let test = std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                std::thread::sleep(Duration::from_secs(2));
                capture::start_capture(handle.clone());
                for _ in 0..100 {
                    std::thread::sleep(Duration::from_millis(250));
                    if handle.state::<AtomicBool>().load(Ordering::SeqCst) {
                        if handle.get_webview_window("capture").is_none() {
                            return;
                        }
                    } else if handle.get_webview_window("capture").is_some() {
                        capture::activate(&handle, true);
                    }
                }
                panic!("Quick Review did not complete the simulated copy and window cleanup");
            }));
            handle.exit(if result.is_ok() { 0 } else { 1 });
        });
        assert_eq!(app.run_return(|_, _| {}), 0);
        test.join().unwrap();
    }
}

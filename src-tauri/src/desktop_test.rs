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
        .manage(Arc::new(Engines::new(Some(settings.clone()))))
        .invoke_handler(tauri::generate_handler![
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
    assert_eq!(
        result,
        0,
        "WebView2 sample or mask check failed"
    );
    assert!(std::fs::read(&settings).unwrap() == br#""memorySaver""#);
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

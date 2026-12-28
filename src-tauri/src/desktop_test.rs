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
    let app = tauri::Builder::default()
        .any_thread()
        .manage(Arc::new(Scanner::default()))
        .manage(Arc::new(crate::text_scan::TextScanner::default()))
        .invoke_handler(tauri::generate_handler![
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
                    const success = imageOK && twoSelected && copied
                    await window.__TAURI_INTERNALS__.invoke('finish',{success,emails,phones})
                  })()
                "#).unwrap();
            }
        })
        .build(context)
        .unwrap();
    let handle = app.handle().clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(75));
        handle.exit(2);
    });
    assert_eq!(
        app.run_return(|_, _| {}),
        0,
        "WebView2 sample or mask check failed"
    );
}

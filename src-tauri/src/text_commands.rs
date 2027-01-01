//! Text never enters the image decoder, OCR pipe or a file.
use crate::{engines::Engines, rules::text::TextMatch};
use arboard::Clipboard;
use std::sync::Arc;

// Match the editor's UTF-16 limit. An embedded NUL would truncate a Windows
// clipboard write. Reject the input instead of silently losing its suffix.
fn check(text: &str, limit: usize) -> Result<(), &'static str> {
    if text.contains('\0') || text.encode_utf16().count() > limit {
        return Err("text_limit");
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn scan_text(
    text: String,
    profiles: tauri::State<'_, crate::profiles::Profiles>,
    state: tauri::State<'_, Arc<Engines>>,
) -> Result<Vec<TextMatch>, &'static str> {
    check(&text, 100_000)?;
    let profile = profiles.snapshot()?;
    let scanner = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        scanner.scan(|workers| workers.text.scan_profile(&text, &profile))
    })
    .await
    .map_err(|_| "scan_failed")
}

#[tauri::command]
pub(crate) fn paste_text() -> Result<String, &'static str> {
    let text = Clipboard::new()
        .and_then(|mut clipboard| clipboard.get_text())
        .map_err(|_| "clipboard")?;
    check(&text, 100_000)?;
    Ok(text)
}

#[tauri::command]
pub(crate) fn copy_text(text: String) -> Result<(), &'static str> {
    // The argument is the final preview only. A one-unit manual selection
    // can expand to four block characters.
    check(&text, 400_000)?;
    Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(text))
        .map_err(|_| "clipboard")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_limits_count_utf16_and_reject_nul() {
        assert!(check("ї📧", 3).is_ok());
        assert!(check("ї📧", 2).is_err());
        assert!(check("first\0second", 100).is_err());
    }
}

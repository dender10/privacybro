#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(test)]
mod desktop_test;
mod engines;
mod pipe;
mod rules;
mod text_commands;
mod text_scan;
mod worker;

use arboard::{Clipboard, ImageData};
use engines::Engines;
use image::{ImageFormat, RgbaImage};
use std::{borrow::Cow, io::Cursor, sync::Arc};
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::Manager;
use worker::Scan;

fn payload(request: &Request<'_>) -> Result<Vec<u8>, &'static str> {
    match request.body() {
        InvokeBody::Raw(data)
            if data.starts_with(b"\x89PNG\r\n\x1a\n") && data.len() <= 100_000_000 =>
        {
            Ok(data.clone())
        }
        _ => Err("image"),
    }
}

#[tauri::command]
async fn scan(
    request: Request<'_>,
    state: tauri::State<'_, Arc<Engines>>,
) -> Result<Scan, &'static str> {
    let data = payload(&request)?;
    let scanner = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || scanner.scan(|workers| workers.image.scan(data)))
        .await
        .map_err(|_| "worker")?
}

#[tauri::command]
async fn paste_image() -> Result<Response, &'static str> {
    let mut clipboard = Clipboard::new().map_err(|_| "clipboard")?;
    let img = clipboard.get_image().map_err(|_| "clipboard")?;
    if img.width.saturating_mul(img.height) > 24_000_000 {
        return Err("large");
    }
    let rgba = RgbaImage::from_raw(img.width as u32, img.height as u32, img.bytes.into_owned())
        .ok_or("image")?;
    let mut png = Cursor::new(Vec::new());
    rgba.write_to(&mut png, ImageFormat::Png)
        .map_err(|_| "image")?;
    Ok(Response::new(png.into_inner()))
}

#[tauri::command]
async fn copy_image(request: Request<'_>) -> Result<(), &'static str> {
    let data = payload(&request)?;
    let rgba = image::load_from_memory_with_format(&data, ImageFormat::Png)
        .map_err(|_| "image")?
        .into_rgba8();
    let img = ImageData {
        width: rgba.width() as usize,
        height: rgba.height() as usize,
        bytes: Cow::Owned(rgba.into_raw()),
    };
    Clipboard::new()
        .and_then(|mut cb| cb.set_image(img))
        .map_err(|_| "clipboard")
}

#[tauri::command]
async fn save_png(request: Request<'_>) -> Result<bool, &'static str> {
    let data = payload(&request)?;
    let file = rfd::AsyncFileDialog::new()
        .add_filter("PNG", &["png"])
        .set_file_name("redacted.png")
        .save_file()
        .await;
    let Some(file) = file else { return Ok(false) };
    // Use exactly the path the user confirmed, including on overwrite.
    if !file
        .path()
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
    {
        return Err("extension");
    }
    std::fs::write(file.path(), data).map_err(|_| "save")?;
    Ok(true)
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let path = app
                .path()
                .app_config_dir()
                .ok()
                .map(|p| p.join("engine-mode.json"));
            app.manage(Arc::new(Engines::new(path)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            engines::engine_mode,
            engines::set_engine_mode,
            scan,
            paste_image,
            copy_image,
            save_png,
            text_commands::scan_text,
            text_commands::paste_text,
            text_commands::copy_text
        ])
        .run(tauri::generate_context!())
        .expect("Unable to launch PrivacyBro");
}

use std::path::Path;

use cliche_shared::ocr::recognize_text;
use cliche_shared::tools::copy_to_clipboard;

pub fn copy_image(path: &Path) -> Result<(), String> {
    let png = std::fs::read(path).map_err(|error| error.to_string())?;
    copy_to_clipboard(&png, "image/png")
}

pub fn read_capture_text(path: &Path) -> Result<String, String> {
    let image = image::open(path)
        .map_err(|error| error.to_string())?
        .to_rgb8();
    recognize_text(&image)
}

pub fn copy_text(text: &str) -> Result<(), String> {
    copy_to_clipboard(text.as_bytes(), "text/plain;charset=utf-8")
}

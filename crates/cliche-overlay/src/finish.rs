use std::path::PathBuf;

use cliche_shared::geometry::Region;
use cliche_shared::ocr::recognize_text;
use cliche_shared::paths::{capture_directory, home_directory};
use cliche_shared::texts::texts;
use cliche_shared::tools::copy_to_clipboard;
use image::RgbImage;

use crate::export::{blurred_pixels, crop_rgb, encode_png, save_capture};
use crate::frame::Frame;
use crate::notify::notify;

const TEXT_PREVIEW_LENGTH: usize = 160;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    Copy,
    ReadText,
}

fn copy_capture(image: &RgbImage) -> Result<PathBuf, String> {
    let png = encode_png(image)?;
    copy_to_clipboard(&png, "image/png")?;
    save_capture(&capture_directory(), &png).map_err(|error| error.to_string())
}

fn preview_of(text: &str) -> String {
    let single_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if single_line.chars().count() <= TEXT_PREVIEW_LENGTH {
        return single_line;
    }
    let mut preview: String = single_line.chars().take(TEXT_PREVIEW_LENGTH).collect();
    preview.push('…');
    preview
}

fn read_text(image: &RgbImage) -> Result<String, String> {
    let text = recognize_text(image)?;
    if !text.is_empty() {
        copy_to_clipboard(text.as_bytes(), "text/plain;charset=utf-8")?;
    }
    Ok(text)
}

pub fn finish(kind: Finish, frame: &Frame, region: Region, blurs: &[Region]) {
    let texts = texts();
    let pixels = blurred_pixels(frame, blurs);
    let image = crop_rgb(&pixels, frame.width, region);
    match kind {
        Finish::Copy => match copy_capture(&image) {
            Ok(path) => {
                let directory = capture_directory();
                let folder = directory
                    .strip_prefix(home_directory())
                    .unwrap_or(&directory);
                notify(
                    texts.capture_copied,
                    &(texts.capture_also_in)(&folder.to_string_lossy()),
                    Some(&path),
                );
            }
            Err(error) => notify(texts.capture_failed, &error, None),
        },
        Finish::ReadText => match read_text(&image) {
            Ok(text) if !text.is_empty() => notify(texts.text_copied, &preview_of(&text), None),
            Ok(_) => notify(texts.no_text_found, texts.no_text_found_hint, None),
            Err(error) => notify(texts.text_reading_failed, &error, None),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_fit_on_one_line() {
        assert_eq!(
            preview_of("Bonjour\n\n  tout   le monde"),
            "Bonjour tout le monde"
        );
        let long = "é".repeat(200);
        assert_eq!(preview_of(&long).chars().count(), TEXT_PREVIEW_LENGTH + 1);
    }
}

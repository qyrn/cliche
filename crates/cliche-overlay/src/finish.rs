use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use cliche_shared::daemon_bus::{CLICK_DOES_NOTHING, CLICK_SHOWS_HISTORY};
use cliche_shared::geometry::Region;
use cliche_shared::ocr::recognize_text;
use cliche_shared::paths::{capture_directory, home_directory, recording_directory};
use cliche_shared::recording::recording_area_of;
use cliche_shared::texts::texts;
use cliche_shared::tools::copy_to_clipboard;
use cliche_shared::window_layout::LogicalRect;
use gtk::glib::prelude::*;
use image::RgbImage;

use crate::export::{blurred_pixels, crop_rgb, encode_png, save_timestamped};
use crate::frame::Frame;
use crate::notify::{call_daemon, notify};

const TEXT_PREVIEW_LENGTH: usize = 160;
const OVERLAY_FADE: Duration = Duration::from_millis(200);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    Copy,
    ReadText,
    Record,
}

fn copy_capture(image: &RgbImage) -> Result<PathBuf, String> {
    let png = encode_png(image)?;
    copy_to_clipboard(&png, "image/png")?;
    save_timestamped(&capture_directory(), "png", &png).map_err(|error| error.to_string())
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

fn start_recording(
    frame: &Frame,
    region: Region,
    screen: Option<LogicalRect>,
) -> Result<(), String> {
    let texts = texts();
    let screen = screen.ok_or(texts.recording_screen_unknown)?;
    let area =
        recording_area_of(region, frame.width, &screen).ok_or(texts.recording_area_too_small)?;
    let path =
        save_timestamped(&recording_directory(), "mp4", &[]).map_err(|error| error.to_string())?;
    thread::sleep(OVERLAY_FADE);
    let screen_origin = (screen.x.round() as i32, screen.y.round() as i32);
    let arguments = (
        (area.x, area.y, area.width, area.height),
        area.scale,
        screen_origin,
        path.to_string_lossy().as_ref(),
    )
        .to_variant();
    call_daemon("StartRecording", &arguments).inspect_err(|_| {
        let _ = fs::remove_file(&path);
    })
}

fn folder_label(directory: &Path) -> String {
    directory
        .strip_prefix(home_directory())
        .unwrap_or(directory)
        .to_string_lossy()
        .into_owned()
}

pub fn finish(
    kind: Finish,
    frame: &Frame,
    region: Region,
    blurs: &[Region],
    screen: Option<LogicalRect>,
) {
    let texts = texts();
    if kind == Finish::Record {
        if let Err(error) = start_recording(frame, region, screen) {
            notify(texts.recording_failed, &error, None, CLICK_DOES_NOTHING);
        }
        return;
    }
    let pixels = blurred_pixels(frame, blurs);
    let image = crop_rgb(&pixels, frame.width, region);
    match kind {
        Finish::Copy => match copy_capture(&image) {
            Ok(path) => {
                let body = (texts.capture_also_in)(&folder_label(&capture_directory()));
                notify(
                    texts.capture_copied,
                    &body,
                    Some(&path),
                    CLICK_SHOWS_HISTORY,
                );
            }
            Err(error) => notify(texts.capture_failed, &error, None, CLICK_DOES_NOTHING),
        },
        Finish::ReadText => match read_text(&image) {
            Ok(text) if !text.is_empty() => notify(
                texts.text_copied,
                &preview_of(&text),
                None,
                CLICK_DOES_NOTHING,
            ),
            Ok(_) => notify(
                texts.no_text_found,
                texts.no_text_found_hint,
                None,
                CLICK_DOES_NOTHING,
            ),
            Err(error) => notify(texts.text_reading_failed, &error, None, CLICK_DOES_NOTHING),
        },
        Finish::Record => {}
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

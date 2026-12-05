use std::collections::HashSet;
use std::fs;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use image::ImageEncoder;
use image::codecs::jpeg::JpegEncoder;

use crate::captures::CaptureEntry;

const THUMBNAIL_WIDTH: u32 = 480;
const THUMBNAIL_QUALITY: u8 = 82;

fn thumbnail_path(directory: &Path, entry: &CaptureEntry) -> PathBuf {
    directory.join(format!("{}.jpg", entry.key()))
}

fn render(source: &Path, target: &Path) -> Result<(), String> {
    let image = image::open(source)
        .map_err(|error| error.to_string())?
        .to_rgb8();
    let width = image.width().clamp(1, THUMBNAIL_WIDTH);
    let height = ((u64::from(image.height()) * u64::from(width)) / u64::from(image.width().max(1)))
        .max(1) as u32;
    let small = image::imageops::thumbnail(&image, width, height);
    let draft = target.with_extension("part");
    let file = fs::File::create(&draft).map_err(|error| error.to_string())?;
    JpegEncoder::new_with_quality(BufWriter::new(file), THUMBNAIL_QUALITY)
        .write_image(
            small.as_raw(),
            width,
            height,
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|error| error.to_string())?;
    fs::rename(draft, target).map_err(|error| error.to_string())
}

pub fn thumbnail_of(directory: &Path, entry: &CaptureEntry) -> Result<PathBuf, String> {
    let path = thumbnail_path(directory, entry);
    if !path.exists() {
        fs::create_dir_all(directory).map_err(|error| error.to_string())?;
        render(&entry.path, &path)?;
    }
    Ok(path)
}

pub fn forget_stale_thumbnails(directory: &Path, entries: &[CaptureEntry]) {
    let wanted: HashSet<PathBuf> = entries
        .iter()
        .map(|entry| thumbnail_path(directory, entry))
        .collect();
    let Ok(items) = fs::read_dir(directory) else {
        return;
    };
    for item in items.filter_map(Result::ok) {
        if !wanted.contains(&item.path()) {
            let _ = fs::remove_file(item.path());
        }
    }
}

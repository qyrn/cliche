use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use cliche_shared::geometry::Region;
use cliche_shared::pixelate::pixelate;
use gtk::glib;
use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder, RgbImage};

use crate::frame::Frame;

pub fn blurred_pixels(frame: &Frame, blurs: &[Region]) -> Vec<u8> {
    let mut pixels = frame.pixels.clone();
    for blur in blurs {
        pixelate(&mut pixels, frame.width as usize, *blur);
    }
    pixels
}

pub fn crop_rgb(pixels: &[u8], frame_width: i32, region: Region) -> RgbImage {
    let width = region.width.max(0) as u32;
    let height = region.height.max(0) as u32;
    let mut cropped = Vec::with_capacity(width as usize * height as usize * 3);
    for row in region.y..region.bottom() {
        let start = (row as usize * frame_width as usize + region.x as usize) * 4;
        let line = &pixels[start..start + width as usize * 4];
        cropped.extend(
            line.as_chunks::<4>()
                .0
                .iter()
                .flat_map(|pixel| [pixel[0], pixel[1], pixel[2]]),
        );
    }
    RgbImage::from_raw(width, height, cropped).unwrap_or_default()
}

pub fn encode_png(image: &RgbImage) -> Result<Vec<u8>, String> {
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            ExtendedColorType::Rgb8,
        )
        .map_err(|error| error.to_string())?;
    Ok(png)
}

fn timestamped_name(stamp: &str, attempt: u32, extension: &str) -> String {
    match attempt {
        0 => format!("{stamp}.{extension}"),
        _ => format!("{stamp}_{}.{extension}", attempt + 1),
    }
}

pub fn save_timestamped(directory: &Path, extension: &str, data: &[u8]) -> io::Result<PathBuf> {
    fs::create_dir_all(directory)?;
    let stamp = glib::DateTime::now_local()
        .and_then(|now| now.format("%Y-%m-%d_%H-%M-%S"))
        .map_err(|error| io::Error::other(error.to_string()))?;
    for attempt in 0.. {
        let path = directory.join(timestamped_name(&stamp, attempt, extension));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(data)?;
                return Ok(path);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("aucun nom de fichier libre"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crops_rgba_rows_into_rgb() {
        let frame = Frame {
            width: 2,
            height: 2,
            pixels: (0..16).collect(),
        };
        let image = crop_rgb(
            &frame.pixels,
            frame.width,
            Region {
                x: 1,
                y: 0,
                width: 1,
                height: 2,
            },
        );
        assert_eq!(image.as_raw(), &vec![4, 5, 6, 12, 13, 14]);
    }

    #[test]
    fn numbers_files_taken_the_same_second() {
        assert_eq!(
            timestamped_name("2026-12-05_09-30-00", 0, "png"),
            "2026-12-05_09-30-00.png"
        );
        assert_eq!(
            timestamped_name("2026-12-05_09-30-00", 1, "mp4"),
            "2026-12-05_09-30-00_2.mp4"
        );
    }
}

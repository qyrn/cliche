use std::collections::HashSet;
use std::io::Write;
use std::process::{Command, Stdio};

use image::RgbImage;
use image::imageops::{FilterType, resize};

use crate::geometry::Region;
use crate::texts::{system_locales, texts};
use crate::tools::spawn_tool;

const FALLBACK_LANGUAGE: &str = "eng";
const MAX_UPSCALE: u32 = 3;
const MAX_READING_PIXELS: f64 = 12_000_000.0;
const TSV_WORD_LEVEL: &str = "5";
const TSV_COLUMNS: usize = 12;

const TESSERACT_LANGUAGES: [(&str, &str); 61] = [
    ("af", "afr"),
    ("ar", "ara"),
    ("be", "bel"),
    ("bg", "bul"),
    ("bn", "ben"),
    ("bs", "bos"),
    ("ca", "cat"),
    ("cs", "ces"),
    ("cy", "cym"),
    ("da", "dan"),
    ("de", "deu"),
    ("el", "ell"),
    ("en", "eng"),
    ("eo", "epo"),
    ("es", "spa"),
    ("et", "est"),
    ("eu", "eus"),
    ("fa", "fas"),
    ("fi", "fin"),
    ("fr", "fra"),
    ("ga", "gle"),
    ("gl", "glg"),
    ("he", "heb"),
    ("hi", "hin"),
    ("hr", "hrv"),
    ("hu", "hun"),
    ("id", "ind"),
    ("is", "isl"),
    ("it", "ita"),
    ("ja", "jpn"),
    ("ka", "kat"),
    ("kk", "kaz"),
    ("km", "khm"),
    ("ko", "kor"),
    ("lt", "lit"),
    ("lv", "lav"),
    ("mk", "mkd"),
    ("ms", "msa"),
    ("mt", "mlt"),
    ("nb", "nor"),
    ("nl", "nld"),
    ("nn", "nor"),
    ("no", "nor"),
    ("pl", "pol"),
    ("pt", "por"),
    ("ro", "ron"),
    ("ru", "rus"),
    ("sk", "slk"),
    ("sl", "slv"),
    ("sq", "sqi"),
    ("sr", "srp"),
    ("sv", "swe"),
    ("sw", "swa"),
    ("ta", "tam"),
    ("te", "tel"),
    ("th", "tha"),
    ("tl", "tgl"),
    ("tr", "tur"),
    ("uk", "ukr"),
    ("ur", "urd"),
    ("uz", "uzb"),
];
const TRADITIONAL_CHINESE_REGIONS: [&str; 4] = ["tw", "hk", "mo", "hant"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecognizedWord {
    pub text: String,
    pub line: String,
    pub bounds: Region,
}

pub fn tesseract_language_for(locale: &str) -> Option<&'static str> {
    let lowered = locale.to_lowercase();
    let mut parts = lowered.split(['-', '_', '.', '@']);
    let language = parts.next().unwrap_or_default();
    if language == "zh" {
        let traditional = parts.any(|part| TRADITIONAL_CHINESE_REGIONS.contains(&part));
        return Some(if traditional { "chi_tra" } else { "chi_sim" });
    }
    TESSERACT_LANGUAGES
        .iter()
        .find(|(code, _)| *code == language)
        .map(|(_, tesseract)| *tesseract)
}

pub fn wanted_reading_languages(locales: &[String]) -> Vec<&'static str> {
    let mut wanted: Vec<&'static str> = Vec::new();
    for language in locales
        .iter()
        .filter_map(|locale| tesseract_language_for(locale))
        .chain([FALLBACK_LANGUAGE])
    {
        if !wanted.contains(&language) {
            wanted.push(language);
        }
    }
    wanted
}

pub fn usable_reading_languages(
    wanted: &[&'static str],
    installed: &HashSet<String>,
) -> Vec<&'static str> {
    let usable: Vec<&'static str> = wanted
        .iter()
        .copied()
        .filter(|language| installed.contains(*language))
        .collect();
    if usable.is_empty() {
        vec![FALLBACK_LANGUAGE]
    } else {
        usable
    }
}

fn installed_languages() -> HashSet<String> {
    let Ok(output) = Command::new("tesseract").arg("--list-langs").output() else {
        return HashSet::new();
    };
    [output.stdout, output.stderr]
        .iter()
        .flat_map(|stream| {
            String::from_utf8_lossy(stream)
                .lines()
                .map(|line| line.trim().to_owned())
                .collect::<Vec<_>>()
        })
        .collect()
}

pub fn reading_languages() -> Vec<&'static str> {
    usable_reading_languages(
        &wanted_reading_languages(&system_locales()),
        &installed_languages(),
    )
}

pub fn reading_scale_for(width: u32, height: u32) -> u32 {
    let pixels = f64::from(width.max(1)) * f64::from(height.max(1));
    let affordable = (MAX_READING_PIXELS / pixels).sqrt().floor() as u32;
    affordable.clamp(1, MAX_UPSCALE)
}

fn portable_pixmap(image: &RgbImage) -> Vec<u8> {
    let mut encoded = format!("P6\n{} {}\n255\n", image.width(), image.height()).into_bytes();
    encoded.extend_from_slice(image.as_raw());
    encoded
}

fn missing_language_packages(stderr: &str) -> Vec<String> {
    stderr
        .split("Failed loading language '")
        .skip(1)
        .filter_map(|rest| rest.split('\'').next())
        .map(|language| format!("tesseract-data-{language}"))
        .collect()
}

fn run_tesseract(image: &RgbImage, extra_arguments: &[&str]) -> Result<String, String> {
    let languages = reading_languages().join("+");
    let mut child = spawn_tool(
        Command::new("tesseract")
            .args(["stdin", "stdout", "-l", &languages])
            .args(extra_arguments)
            .env("OMP_THREAD_LIMIT", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
        "tesseract",
    )?;
    let input = portable_pixmap(image);
    let mut stdin = child.stdin.take().ok_or("tesseract sans entrée")?;
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let output = child
        .wait_with_output()
        .map_err(|error| error.to_string())?;
    let _ = writer.join();
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let missing = missing_language_packages(&stderr);
    if missing.is_empty() {
        Err(stderr.trim().to_owned())
    } else {
        Err((texts().missing_reading_languages)(&missing))
    }
}

fn enlarged_for_reading(image: &RgbImage) -> (RgbImage, u32) {
    let scale = reading_scale_for(image.width(), image.height());
    if scale == 1 {
        return (image.clone(), 1);
    }
    (
        resize(
            image,
            image.width() * scale,
            image.height() * scale,
            FilterType::CatmullRom,
        ),
        scale,
    )
}

fn tidy_recognized_text(raw: &str) -> String {
    let mut tidy = String::new();
    let mut blank_lines = 0;
    for line in raw.lines().map(str::trim_end) {
        if line.is_empty() {
            blank_lines += 1;
            continue;
        }
        if !tidy.is_empty() {
            tidy.push_str(if blank_lines > 0 { "\n\n" } else { "\n" });
        }
        blank_lines = 0;
        tidy.push_str(line);
    }
    tidy
}

pub fn recognize_text(image: &RgbImage) -> Result<String, String> {
    let (enlarged, _) = enlarged_for_reading(image);
    Ok(tidy_recognized_text(&run_tesseract(&enlarged, &[])?))
}

pub fn words_from_tsv(tsv: &str, scale: u32) -> Vec<RecognizedWord> {
    let scale = f64::from(scale);
    tsv.lines()
        .skip(1)
        .filter_map(|row| {
            let cells: Vec<&str> = row.split('\t').collect();
            let text = cells.get(TSV_COLUMNS - 1)?.trim();
            if cells.len() < TSV_COLUMNS || cells[0] != TSV_WORD_LEVEL || text.is_empty() {
                return None;
            }
            let numbers: Vec<f64> = cells[6..10]
                .iter()
                .filter_map(|cell| cell.parse().ok())
                .collect();
            let [left, top, width, height] = numbers.as_slice() else {
                return None;
            };
            Some(RecognizedWord {
                text: text.to_owned(),
                line: cells[1..5].join("."),
                bounds: Region {
                    x: (left / scale).floor() as i32,
                    y: (top / scale).floor() as i32,
                    width: (width / scale).ceil() as i32,
                    height: (height / scale).ceil() as i32,
                },
            })
        })
        .collect()
}

pub fn recognize_words(image: &RgbImage) -> Result<Vec<RecognizedWord>, String> {
    let (enlarged, scale) = enlarged_for_reading(image);
    Ok(words_from_tsv(&run_tesseract(&enlarged, &["tsv"])?, scale))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_locales_to_tesseract_languages() {
        assert_eq!(tesseract_language_for("fr_FR.UTF-8"), Some("fra"));
        assert_eq!(tesseract_language_for("zh_TW"), Some("chi_tra"));
        assert_eq!(tesseract_language_for("zh_CN"), Some("chi_sim"));
        assert_eq!(tesseract_language_for("xx"), None);
    }

    #[test]
    fn always_falls_back_to_english() {
        let wanted = wanted_reading_languages(&["fr_FR.UTF-8".to_owned(), "fr".to_owned()]);
        assert_eq!(wanted, vec!["fra", "eng"]);
        let installed = HashSet::from(["eng".to_owned()]);
        assert_eq!(usable_reading_languages(&wanted, &installed), vec!["eng"]);
    }

    #[test]
    fn enlarges_small_images_up_to_three_times() {
        assert_eq!(reading_scale_for(400, 300), 3);
        assert_eq!(reading_scale_for(4000, 3000), 1);
    }

    #[test]
    fn reads_word_boxes_from_tsv() {
        let tsv = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
                   5\t1\t1\t1\t1\t1\t30\t60\t90\t31\t96\tBonjour\n\
                   4\t1\t1\t1\t1\t0\t30\t60\t90\t31\t-1\t\n";
        let words = words_from_tsv(tsv, 3);
        assert_eq!(words.len(), 1);
        assert_eq!(
            words[0].bounds,
            Region {
                x: 10,
                y: 20,
                width: 30,
                height: 11
            }
        );
        assert_eq!(words[0].line, "1.1.1.1");
    }

    #[test]
    fn keeps_at_most_one_blank_line() {
        assert_eq!(tidy_recognized_text("a  \n\n\n\nb\nc\n"), "a\n\nb\nc");
    }

    #[test]
    fn names_missing_language_packages() {
        let stderr = "Failed loading language 'fra'\nTesseract couldn't load any languages!";
        assert_eq!(
            missing_language_packages(stderr),
            vec!["tesseract-data-fra"]
        );
    }
}

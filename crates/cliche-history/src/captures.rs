use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, PartialEq)]
pub struct CaptureEntry {
    pub name: String,
    pub path: PathBuf,
    pub taken_at: f64,
}

impl CaptureEntry {
    pub fn key(&self) -> String {
        format!("{}.{}", self.name, self.taken_at as u64)
    }
}

pub fn milliseconds_since_epoch(time: SystemTime) -> f64 {
    let elapsed = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    elapsed.as_secs() as f64 * 1000.0 + f64::from(elapsed.subsec_nanos()) / 1_000_000.0
}

fn is_capture(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
}

pub fn list_captures(directory: &Path) -> io::Result<Vec<CaptureEntry>> {
    let mut entries: Vec<CaptureEntry> = fs::read_dir(directory)?
        .filter_map(Result::ok)
        .filter(|item| is_capture(&item.path()))
        .filter_map(|item| {
            let metadata = item.metadata().ok().filter(fs::Metadata::is_file)?;
            Some(CaptureEntry {
                name: item.file_name().into_string().ok()?,
                path: item.path(),
                taken_at: milliseconds_since_epoch(metadata.modified().ok()?),
            })
        })
        .collect();
    entries.sort_by(|left, right| right.taken_at.total_cmp(&left.taken_at));
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_only_png_captures_newest_first() {
        let directory =
            std::env::temp_dir().join(format!("cliche-captures-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        for name in ["old.png", "notes.txt", "new.PNG"] {
            fs::write(directory.join(name), b"x").unwrap();
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        let names: Vec<String> = list_captures(&directory)
            .unwrap()
            .into_iter()
            .map(|entry| entry.name)
            .collect();
        fs::remove_dir_all(&directory).unwrap();
        assert_eq!(names, ["new.PNG", "old.png"]);
    }
}

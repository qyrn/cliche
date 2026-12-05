use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::captures::CaptureEntry;

const SAME_TIME_TOLERANCE_MS: f64 = 0.01;

#[derive(Clone, Debug, Deserialize, Serialize)]
struct StoredText {
    #[serde(rename = "modifiedAt")]
    modified_at: f64,
    text: String,
}

pub struct TextIndex {
    file: PathBuf,
    stored: HashMap<String, StoredText>,
}

impl TextIndex {
    pub fn open(file: PathBuf) -> Self {
        let stored = fs::read_to_string(&file)
            .ok()
            .and_then(|content| {
                serde_json::from_str::<HashMap<String, serde_json::Value>>(&content).ok()
            })
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(name, value)| Some((name, serde_json::from_value(value).ok()?)))
            .collect();
        Self { file, stored }
    }

    pub fn text_of(&self, entry: &CaptureEntry) -> Option<&str> {
        self.stored
            .get(&entry.name)
            .filter(|known| (known.modified_at - entry.taken_at).abs() < SAME_TIME_TOLERANCE_MS)
            .map(|known| known.text.as_str())
    }

    pub fn remember(&mut self, entry: &CaptureEntry, text: String) {
        self.stored.insert(
            entry.name.clone(),
            StoredText {
                modified_at: entry.taken_at,
                text,
            },
        );
    }

    pub fn keep_only(&mut self, entries: &[CaptureEntry]) {
        let names: HashSet<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
        self.stored.retain(|name, _| names.contains(name.as_str()));
    }

    pub fn save(&self) -> io::Result<()> {
        if let Some(directory) = self.file.parent() {
            fs::create_dir_all(directory)?;
        }
        let draft = self.file.with_extension("json.tmp");
        fs::write(&draft, serde_json::to_vec(&self.stored)?)?;
        fs::rename(draft, &self.file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, taken_at: f64) -> CaptureEntry {
        CaptureEntry {
            name: name.to_owned(),
            path: PathBuf::from(name),
            taken_at,
        }
    }

    #[test]
    fn reads_the_electron_index_and_ignores_changed_files() {
        let file = std::env::temp_dir().join(format!("cliche-index-{}.json", std::process::id()));
        fs::write(
            &file,
            r#"{"a.png":{"modifiedAt":1793744010058.2654,"text":"bonjour"},"b.png":{"oops":1}}"#,
        )
        .unwrap();
        let mut index = TextIndex::open(file.clone());
        assert_eq!(
            index.text_of(&entry("a.png", 1793744010058.2654)),
            Some("bonjour")
        );
        assert_eq!(index.text_of(&entry("a.png", 1793744010999.0)), None);
        assert_eq!(index.text_of(&entry("b.png", 1.0)), None);
        index.remember(&entry("c.png", 5.0), "salut".to_owned());
        index.keep_only(&[entry("c.png", 5.0)]);
        index.save().unwrap();
        let reopened = TextIndex::open(file.clone());
        fs::remove_file(&file).unwrap();
        assert_eq!(reopened.text_of(&entry("c.png", 5.0)), Some("salut"));
        assert_eq!(reopened.text_of(&entry("a.png", 1793744010058.2654)), None);
    }
}

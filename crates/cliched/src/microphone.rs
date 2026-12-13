use std::fs;
use std::io;
use std::path::PathBuf;

use cliche_shared::paths::app_config_directory;

pub const DEFAULT_MICROPHONE: &str = "@DEFAULT_SOURCE@";
const ENABLED_MARKER: &str = "record-microphone";

fn marker_path() -> PathBuf {
    app_config_directory().join(ENABLED_MARKER)
}

pub fn is_microphone_recorded() -> bool {
    marker_path().exists()
}

pub fn set_microphone_recorded(enabled: bool) -> io::Result<()> {
    let path = marker_path();
    if enabled {
        fs::create_dir_all(app_config_directory())?;
        return fs::write(path, "");
    }
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

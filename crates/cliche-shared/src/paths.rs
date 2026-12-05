use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub fn home_directory() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub fn config_directory() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home_directory().join(".config"))
}

pub fn app_config_directory() -> PathBuf {
    config_directory().join("cliche")
}

pub fn thumbnail_directory() -> PathBuf {
    env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home_directory().join(".cache"))
        .join("cliche")
        .join("thumbnails")
}

fn user_directory(key: &str, fallback: &str) -> PathBuf {
    let home = home_directory();
    let configured = fs::read_to_string(config_directory().join("user-dirs.dirs"))
        .ok()
        .and_then(|content| user_directory_in(&content, key, &home));
    configured.unwrap_or_else(|| home.join(fallback))
}

fn user_directory_in(content: &str, key: &str, home: &Path) -> Option<PathBuf> {
    let prefix = format!("XDG_{key}_DIR=");
    let value = content
        .lines()
        .find_map(|line| line.trim().strip_prefix(&prefix))?;
    let value = value.trim_matches('"');
    let path = match value.strip_prefix("$HOME") {
        Some(rest) => home.join(rest.trim_start_matches('/')),
        None => PathBuf::from(value),
    };
    path.is_absolute().then_some(path)
}

pub fn capture_directory() -> PathBuf {
    user_directory("PICTURES", "Pictures").join("Screenshots")
}

pub fn recording_directory() -> PathBuf {
    user_directory("VIDEOS", "Videos").join("Screencasts")
}

pub fn resource_directory() -> PathBuf {
    if let Some(path) = env::var_os("CLICHE_RESOURCES") {
        return PathBuf::from(path);
    }
    let executable = env::current_exe().unwrap_or_default();

    executable
        .parent()
        .and_then(Path::parent)
        .map(|prefix| prefix.join("share/cliche"))
        .unwrap_or_default()
}

pub fn sibling_executable(name: &str) -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|executable| executable.parent().map(|directory| directory.join(name)))
        .unwrap_or_else(|| PathBuf::from(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_home_relative_directory() {
        let content = "# comment\nXDG_PICTURES_DIR=\"$HOME/Images\"\n";
        assert_eq!(
            user_directory_in(content, "PICTURES", Path::new("/home/me")),
            Some(PathBuf::from("/home/me/Images"))
        );
    }

    #[test]
    fn reads_absolute_directory() {
        let content = "XDG_VIDEOS_DIR=\"/data/videos\"\n";
        assert_eq!(
            user_directory_in(content, "VIDEOS", Path::new("/home/me")),
            Some(PathBuf::from("/data/videos"))
        );
    }

    #[test]
    fn ignores_missing_key() {
        assert_eq!(user_directory_in("", "VIDEOS", Path::new("/home/me")), None);
    }
}

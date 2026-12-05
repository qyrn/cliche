use std::fs;
use std::io;
use std::path::PathBuf;

use cliche_shared::paths::{app_config_directory, config_directory, resource_directory};

const CONFIGURED_MARKER: &str = "autostart-configured";
const INSTALLED_PREFIXES: [&str; 2] = ["/usr/", "/opt/"];

fn autostart_path() -> PathBuf {
    config_directory().join("autostart/cliche.desktop")
}

fn current_executable() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

pub fn can_launch_at_login() -> bool {
    current_executable()
        .and_then(|path| path.to_str().map(str::to_owned))
        .is_some_and(|path| {
            INSTALLED_PREFIXES
                .iter()
                .any(|prefix| path.starts_with(prefix))
        })
}

pub fn is_launched_at_login() -> bool {
    autostart_path().exists()
}

fn autostart_entry() -> String {
    let executable = current_executable().unwrap_or_default();
    let icon = resource_directory().join("icon.png");
    format!(
        "[Desktop Entry]\nType=Application\nName=cliché\nExec=\"{}\" --hidden\nIcon={}\nNoDisplay=true\nTerminal=false\n",
        executable.display(),
        icon.display()
    )
}

pub fn set_launch_at_login(enabled: bool) -> io::Result<()> {
    let path = autostart_path();
    if !enabled {
        return match fs::remove_file(&path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        };
    }
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    fs::write(path, autostart_entry())
}

pub fn prepare_launch_at_login() -> io::Result<()> {
    if !can_launch_at_login() {
        return Ok(());
    }
    let marker = app_config_directory().join(CONFIGURED_MARKER);
    let first_run = !marker.exists();
    if first_run || is_launched_at_login() {
        set_launch_at_login(true)?;
    }
    if first_run {
        fs::create_dir_all(app_config_directory())?;
        fs::write(marker, "")?;
    }
    Ok(())
}

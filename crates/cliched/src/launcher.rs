use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::process::{Child, Command};

use cliche_shared::paths::sibling_executable;

pub fn launch(executable: &str) -> io::Result<Child> {
    Command::new(sibling_executable(executable)).spawn()
}

pub fn open_directory(directory: &Path) -> io::Result<()> {
    std::fs::create_dir_all(directory)?;
    Command::new("xdg-open").arg(directory).spawn().map(drop)
}

pub fn launch_watched(executable: &str, running: &Arc<AtomicBool>) -> io::Result<()> {
    let mut child = launch(executable)?;
    running.store(true, Ordering::Relaxed);
    let running = Arc::clone(running);
    tokio::spawn(async move {
        let _ = child.wait().await;
        running.store(false, Ordering::Relaxed);
    });
    Ok(())
}

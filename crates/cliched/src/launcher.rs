use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cliche_shared::paths::sibling_executable;
use tokio::process::{Child, Command};

pub fn launch(executable: &str, arguments: &[String]) -> io::Result<Child> {
    Command::new(sibling_executable(executable))
        .args(arguments)
        .kill_on_drop(false)
        .spawn()
}

pub fn launch_without_gpu(executable: &str, arguments: &[String]) -> io::Result<Child> {
    Command::new(sibling_executable(executable))
        .args(arguments)
        .env("GSK_RENDERER", "cairo")
        .kill_on_drop(false)
        .spawn()
}

pub fn launch_watched(executable: &str, running: &Arc<AtomicBool>) -> io::Result<()> {
    let mut child = launch_without_gpu(executable, &[])?;
    running.store(true, Ordering::Relaxed);
    let running = Arc::clone(running);
    tokio::spawn(async move {
        let _ = child.wait().await;
        running.store(false, Ordering::Relaxed);
    });
    Ok(())
}

pub fn open_directory(directory: &Path) -> io::Result<()> {
    std::fs::create_dir_all(directory)?;
    Command::new("xdg-open").arg(directory).spawn().map(drop)
}

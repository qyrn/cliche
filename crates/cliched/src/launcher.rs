use std::io;
use std::path::Path;

use tokio::process::{Child, Command};

use cliche_shared::paths::sibling_executable;

pub fn launch(executable: &str) -> io::Result<Child> {
    Command::new(sibling_executable(executable)).spawn()
}

pub fn open_directory(directory: &Path) -> io::Result<()> {
    std::fs::create_dir_all(directory)?;
    Command::new("xdg-open").arg(directory).spawn().map(drop)
}

pub fn is_running(child: &mut Option<Child>) -> bool {
    child
        .as_mut()
        .is_some_and(|process| matches!(process.try_wait(), Ok(None)))
}

use std::io::{self, Write};
use std::process::{Child, Command, Stdio};

use crate::texts::texts;

fn package_of(tool: &str) -> &str {
    match tool {
        "wl-copy" => "wl-clipboard",
        other => other,
    }
}

pub fn spawn_tool(command: &mut Command, tool: &str) -> Result<Child, String> {
    command.spawn().map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => (texts().missing_tool)(tool, package_of(tool)),
        _ => error.to_string(),
    })
}

pub fn copy_to_clipboard(data: &[u8], mime_type: &str) -> Result<(), String> {
    let mut child = spawn_tool(
        Command::new("wl-copy")
            .args(["--type", mime_type])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
        "wl-copy",
    )?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(data).map_err(|error| error.to_string())?;
    }
    let status = child.wait().map_err(|error| error.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "wl-copy a quitté avec le code {}",
            status.code().unwrap_or(-1)
        ))
    }
}

pub fn file_uri(path: &std::path::Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut uri = String::from("file://");
    for byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(byte) {
            uri.push(char::from(*byte));
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_uris_escape_spaces_and_accents() {
        let uri = file_uri(std::path::Path::new("/home/me/Vidéos/mon film.mp4"));
        assert_eq!(uri, "file:///home/me/Vid%C3%A9os/mon%20film.mp4");
    }
}

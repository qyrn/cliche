use std::io::Read;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use cliche_shared::paths::resource_directory;
use cliche_shared::texts::texts;
use cliche_shared::window_layout::{WindowLayout, parse_window_layout};

const LAYOUT_TIMEOUT: Duration = Duration::from_secs(3);
const LAYOUT_POLL: Duration = Duration::from_millis(10);

pub struct Frame {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u8>,
}

pub struct Grab {
    pub frame: Frame,
    pub layout: Option<WindowLayout>,
}

fn helper(name: &str) -> Command {
    Command::new(resource_directory().join("bin").join(name))
}

fn parse_grab_output(output: Vec<u8>) -> Option<Frame> {
    let header_end = output.iter().position(|&byte| byte == b'\n')?;
    let header = std::str::from_utf8(&output[..header_end]).ok()?;
    let mut sizes = header.split(' ').map(str::parse::<i32>);
    let (Some(Ok(width)), Some(Ok(height))) = (sizes.next(), sizes.next()) else {
        return None;
    };
    let mut pixels = output;
    pixels.drain(..=header_end);
    let expected = usize::try_from(width).ok()? * usize::try_from(height).ok()? * 4;
    (width > 0 && height > 0 && pixels.len() == expected).then_some(Frame {
        width,
        height,
        pixels,
    })
}

fn grab_pixels() -> Result<Frame, String> {
    let output = helper("kwin-grab")
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    parse_grab_output(output.stdout).ok_or_else(|| texts().unreadable_helper_answer.to_owned())
}

fn grab_layout() -> Option<WindowLayout> {
    let mut child = helper("kwin-windows")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let reader = thread::spawn(move || {
        let mut json = String::new();
        stdout.read_to_string(&mut json).map(|_| json)
    });
    let started = Instant::now();
    while child.try_wait().ok()?.is_none() {
        if started.elapsed() > LAYOUT_TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        thread::sleep(LAYOUT_POLL);
    }
    let json = reader.join().ok()?.ok()?;
    parse_window_layout(&json)
}

pub fn grab_active_screen() -> Result<Grab, String> {
    let layout = thread::spawn(grab_layout);
    let frame = grab_pixels()?;
    Ok(Grab {
        frame,
        layout: layout.join().ok().flatten(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_helper_header_and_pixels() {
        let mut output = b"2 1\n".to_vec();
        output.extend_from_slice(&[1, 2, 3, 255, 4, 5, 6, 255]);
        let frame = parse_grab_output(output).expect("frame");
        assert_eq!((frame.width, frame.height, frame.pixels.len()), (2, 1, 8));
    }

    #[test]
    fn rejects_a_truncated_answer() {
        assert!(parse_grab_output(b"2 2\n\x01\x02".to_vec()).is_none());
    }
}

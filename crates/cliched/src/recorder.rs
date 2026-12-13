use std::io;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use cliche_shared::geometry::Region;
use cliche_shared::paths::resource_directory;
use cliche_shared::recording::RecordingArea;
use rustix::process::{Pid, Signal, kill_process};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::{Child, Command as Process};
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::oneshot;

use crate::command::Command;

const STARTED_LINE: &str = "recording";
const STOP_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Clone, Debug, PartialEq)]
pub struct RecordingRequest {
    pub area: RecordingArea,
    pub screen_origin: (i32, i32),
    pub path: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordingEnd {
    pub success: bool,
    pub started: bool,
    pub detail: String,
}

pub struct Recording {
    pub request: RecordingRequest,
    pub indicator: Option<Child>,
    stop: Option<oneshot::Sender<()>>,
}

impl RecordingRequest {
    pub fn on_screen(&self) -> Region {
        Region {
            x: self.area.x - self.screen_origin.0,
            y: self.area.y - self.screen_origin.1,
            width: self.area.width,
            height: self.area.height,
        }
    }
}

impl Recording {
    pub fn stop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

fn interrupt(child: &Child) {
    let pid = child
        .id()
        .and_then(|id| i32::try_from(id).ok())
        .and_then(Pid::from_raw);
    if let Some(pid) = pid {
        let _ = kill_process(pid, Signal::INT);
    }
}

async fn follow(mut child: Child, stop: oneshot::Receiver<()>, commands: UnboundedSender<Command>) {
    let mut errors = child.stderr.take();
    let collect_errors = tokio::spawn(async move {
        let mut detail = String::new();
        if let Some(errors) = errors.as_mut() {
            let _ = errors.read_to_string(&mut detail).await;
        }
        detail
    });
    let mut lines = child
        .stdout
        .take()
        .map(|stdout| BufReader::new(stdout).lines());
    let mut stop = stop;
    let mut started = false;
    let mut stopping = false;
    let deadline = tokio::time::sleep(Duration::MAX);
    tokio::pin!(deadline);
    let status = loop {
        tokio::select! {
            line = async { lines.as_mut()?.next_line().await.ok().flatten() }, if lines.is_some() => match line {
                Some(line) if !started && line.contains(STARTED_LINE) => {
                    started = true;
                    let _ = commands.send(Command::RecordingStarted);
                }
                Some(_) => {}
                None => lines = None,
            },
            _ = &mut stop, if !stopping => {
                stopping = true;
                interrupt(&child);
                deadline.as_mut().reset(tokio::time::Instant::now() + STOP_TIMEOUT);
            }
            () = &mut deadline, if stopping => { let _ = child.start_kill(); }
            status = child.wait() => break status,
        }
    };
    let detail = collect_errors.await.unwrap_or_default().trim().to_owned();
    let success = status.is_ok_and(|status| status.success());
    let _ = commands.send(Command::RecordingEnded(RecordingEnd {
        success,
        started,
        detail,
    }));
}

pub fn start(
    request: RecordingRequest,
    audio_monitor: &str,
    microphone: Option<&str>,
    commands: UnboundedSender<Command>,
) -> io::Result<Recording> {
    let area = request.area;
    let child = Process::new(resource_directory().join("bin/kwin-record"))
        .args([area.x, area.y, area.width, area.height].map(|value| value.to_string()))
        .arg(area.scale.to_string())
        .arg(&request.path)
        .arg(audio_monitor)
        .args(microphone)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let (stop, stopped) = oneshot::channel();
    tokio::spawn(follow(child, stopped, commands));
    Ok(Recording {
        request,
        indicator: None,
        stop: Some(stop),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_indicator_works_in_screen_coordinates() {
        let request = RecordingRequest {
            area: RecordingArea {
                x: 1930,
                y: 140,
                width: 300,
                height: 200,
                scale: 1.0,
            },
            screen_origin: (1920, 120),
            path: PathBuf::from("/tmp/video.mp4"),
        };
        assert_eq!(
            request.on_screen(),
            Region {
                x: 10,
                y: 20,
                width: 300,
                height: 200
            }
        );
    }
}

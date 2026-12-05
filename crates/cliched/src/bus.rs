use std::path::{Path, PathBuf};

use cliche_shared::daemon_bus::{BUS_NAME, CLICK_SHOWS_HISTORY, OBJECT_PATH};
use cliche_shared::paths::recording_directory;
use cliche_shared::recording::RecordingArea;
use tokio::sync::mpsc::UnboundedSender;
use zbus::{Connection, fdo, interface};

use crate::command::Command;
use crate::notify::Click;
use crate::recorder::RecordingRequest;

const MIN_RECORDING_SIDE: i32 = 2;

pub struct DaemonInterface {
    pub commands: UnboundedSender<Command>,
}

fn is_fresh_recording_file(path: &Path) -> bool {
    path.parent() == Some(recording_directory().as_path())
        && path.extension().is_some_and(|extension| extension == "mp4")
        && path
            .metadata()
            .is_ok_and(|metadata| metadata.is_file() && metadata.len() == 0)
}

fn optional_path(path: &str) -> Option<PathBuf> {
    (!path.is_empty()).then(|| PathBuf::from(path))
}

#[interface(name = "io.github.qyrn.Cliche")]
impl DaemonInterface {
    fn capture(&self) {
        let _ = self.commands.send(Command::Capture);
    }

    fn show_history(&self) {
        let _ = self.commands.send(Command::ShowHistory);
    }

    fn notify(&self, summary: String, body: String, image: String, click: String) {
        let click = (click == CLICK_SHOWS_HISTORY).then_some(Click::ShowHistory);
        let _ = self.commands.send(Command::Notify {
            summary,
            body,
            image: optional_path(&image),
            click,
        });
    }

    fn start_recording(
        &self,
        area: (i32, i32, i32, i32),
        scale: f64,
        screen_origin: (i32, i32),
        path: String,
    ) -> fdo::Result<()> {
        let (x, y, width, height) = area;
        let path = PathBuf::from(path);
        let usable = width >= MIN_RECORDING_SIDE
            && height >= MIN_RECORDING_SIDE
            && scale.is_finite()
            && scale > 0.0;
        if !usable || !is_fresh_recording_file(&path) {
            return Err(fdo::Error::InvalidArgs(
                "Demande d'enregistrement invalide".to_owned(),
            ));
        }
        let area = RecordingArea {
            x,
            y,
            width,
            height,
            scale,
        };
        let _ = self
            .commands
            .send(Command::StartRecording(RecordingRequest {
                area,
                screen_origin,
                path,
            }));
        Ok(())
    }
}

pub async fn forward_to_running_instance(
    connection: &Connection,
    command: Option<&Command>,
) -> zbus::Result<()> {
    let method = match command {
        Some(Command::Capture) => "Capture",
        Some(_) => "ShowHistory",
        None => return Ok(()),
    };
    connection
        .call_method(Some(BUS_NAME), OBJECT_PATH, Some(BUS_NAME), method, &())
        .await
        .map(drop)
}

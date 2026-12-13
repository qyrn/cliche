use std::path::PathBuf;

use crate::notify::Click;
use crate::recorder::{RecordingEnd, RecordingRequest};

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Capture,
    ShowHistory,
    ShowFile(PathBuf),
    OpenCaptures,
    OpenVideos,
    SetLaunchAtLogin(bool),
    SetRecordMicrophone(bool),
    Notify {
        summary: String,
        body: String,
        image: Option<PathBuf>,
        click: Option<Click>,
    },
    StartRecording(RecordingRequest),
    RecordingStarted,
    StopRecording,
    RecordingEnded(RecordingEnd),
    Quit,
}

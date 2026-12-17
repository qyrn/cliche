use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use cliche_shared::paths::{capture_directory, home_directory, recording_directory};
use cliche_shared::texts::Texts;
use cliche_shared::tools::{copy_to_clipboard, file_uri};
use ksni::Handle;
use tokio::sync::mpsc::UnboundedSender;
use zbus::Connection;

use crate::audio_output::heard_audio_monitor;
use crate::autostart;
use crate::command::Command;
use crate::launcher;
use crate::microphone::{self, DEFAULT_MICROPHONE};
use crate::notify::{Click, Notifier, show_in_file_manager};
use crate::recorder::{self, Recording, RecordingEnd, RecordingRequest};
use crate::recording_tools::find_missing_recording_packages;
use crate::tray::CaptureTray;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Exit,
}

pub struct Daemon {
    pub connection: Connection,
    pub notifier: Notifier,
    pub texts: &'static Texts,
    pub commands: UnboundedSender<Command>,
    pub tray: Option<Handle<CaptureTray>>,
    overlay_running: Arc<AtomicBool>,
    recording: Option<Recording>,
    quitting: bool,
}

fn folder_label(directory: &Path) -> String {
    directory
        .strip_prefix(home_directory())
        .unwrap_or(directory)
        .to_string_lossy()
        .into_owned()
}

fn open_logged(directory: &Path) {
    if let Err(error) = launcher::open_directory(directory) {
        eprintln!("Impossible d'ouvrir {} : {error}", directory.display());
    }
}

impl Daemon {
    pub fn new(
        connection: Connection,
        texts: &'static Texts,
        commands: UnboundedSender<Command>,
        tray: Option<Handle<CaptureTray>>,
    ) -> Self {
        Self {
            notifier: Notifier::new(connection.clone()),
            connection,
            texts,
            commands,
            tray,
            overlay_running: Arc::default(),
            recording: None,
            quitting: false,
        }
    }

    async fn report(&self, summary: &str, detail: &str) {
        self.notifier.notify(summary, detail, None, None).await;
    }

    async fn show_recording_in_tray(&self, recording: bool) {
        if let Some(tray) = &self.tray {
            tray.update(|tray| tray.recording = recording).await;
        }
    }

    pub async fn run(&mut self, command: Command) -> Flow {
        match command {
            Command::Capture if self.recording.is_some() => self.stop_recording(),
            Command::Capture => self.open_overlay().await,
            Command::ShowHistory => {
                if let Err(error) = launcher::launch("cliche-history", &[]) {
                    eprintln!("Impossible d'ouvrir l'historique : {error}");
                }
            }
            Command::ShowFile(path) => {
                if show_in_file_manager(&self.connection, &path).await.is_err() {
                    open_logged(path.parent().unwrap_or(&path));
                }
            }
            Command::OpenCaptures => open_logged(&capture_directory()),
            Command::OpenVideos => open_logged(&recording_directory()),
            Command::SetLaunchAtLogin(enabled) => {
                if let Err(error) = autostart::set_launch_at_login(enabled) {
                    eprintln!("Impossible de changer le lancement au démarrage : {error}");
                }
            }
            Command::SetRecordMicrophone(enabled) => {
                if let Err(error) = microphone::set_microphone_recorded(enabled) {
                    eprintln!("Impossible d'enregistrer le choix du micro : {error}");
                }
            }
            Command::Notify {
                summary,
                body,
                image,
                click,
            } => {
                self.notifier
                    .notify(&summary, &body, image.as_deref(), click)
                    .await;
            }
            Command::StartRecording(request) => self.start_recording(request).await,
            Command::RecordingStarted => self.recording_started().await,
            Command::StopRecording => self.stop_recording(),
            Command::RecordingEnded(end) => return self.recording_ended(end).await,
            Command::Quit => return self.quit(),
        }
        Flow::Continue
    }

    pub fn quit(&mut self) -> Flow {
        if self.recording.is_none() {
            return Flow::Exit;
        }
        self.quitting = true;
        self.stop_recording();
        Flow::Continue
    }

    async fn open_overlay(&self) {
        if self.overlay_running.load(Ordering::Relaxed) {
            return;
        }
        if let Err(error) = launcher::launch_watched("cliche-overlay", &self.overlay_running) {
            self.report(self.texts.capture_failed, &error.to_string())
                .await;
        }
    }

    async fn start_recording(&mut self, request: RecordingRequest) {
        if self.recording.is_some() {
            return;
        }
        let missing = find_missing_recording_packages().await;
        if !missing.is_empty() {
            let _ = std::fs::remove_file(&request.path);
            self.report(
                self.texts.recording_failed,
                &(self.texts.recording_needs_packages)(&missing),
            )
            .await;
            return;
        }
        let audio_monitor = heard_audio_monitor().await;
        let path = request.path.clone();
        let microphone = microphone::is_microphone_recorded().then_some(DEFAULT_MICROPHONE);
        match recorder::start(request, &audio_monitor, microphone, self.commands.clone()) {
            Ok(recording) => {
                self.recording = Some(recording);
                self.show_recording_in_tray(true).await;
            }
            Err(error) => {
                let _ = std::fs::remove_file(&path);
                self.report(self.texts.recording_failed, &error.to_string())
                    .await;
            }
        }
    }

    async fn recording_started(&mut self) {
        let Some(recording) = self.recording.as_mut() else {
            return;
        };
        let region = recording.request.on_screen();
        let (screen_x, screen_y) = recording.request.screen_origin;
        let arguments = [
            screen_x,
            screen_y,
            region.x,
            region.y,
            region.width,
            region.height,
        ]
        .map(|value| value.to_string());
        match launcher::launch_without_gpu("cliche-indicator", &arguments) {
            Ok(indicator) => recording.indicator = Some(indicator),
            Err(error) => {
                eprintln!("Impossible d'afficher l'indicateur d'enregistrement : {error}")
            }
        }
        self.report(
            self.texts.recording_started,
            self.texts.recording_started_hint,
        )
        .await;
    }

    fn stop_recording(&mut self) {
        if let Some(recording) = self.recording.as_mut() {
            recording.stop();
        }
    }

    async fn recording_ended(&mut self, end: RecordingEnd) -> Flow {
        let Some(mut recording) = self.recording.take() else {
            return Flow::Continue;
        };
        if let Some(indicator) = recording.indicator.as_mut() {
            let _ = indicator.start_kill();
        }
        self.show_recording_in_tray(false).await;
        let path = recording.request.path;
        let has_content = path.metadata().is_ok_and(|metadata| metadata.len() > 0);
        if end.started && end.success && has_content {
            let uri_list = format!("{}\r\n", file_uri(&path));
            let copied = tokio::task::spawn_blocking(move || {
                copy_to_clipboard(uri_list.as_bytes(), "text/uri-list")
            })
            .await;
            if let Ok(Err(error)) = copied {
                eprintln!("Impossible de copier la vidéo : {error}");
            }
            let body = (self.texts.recording_also_in)(&folder_label(&recording_directory()));
            self.notifier
                .notify(
                    self.texts.recording_saved,
                    &body,
                    None,
                    Some(Click::ShowFile(path)),
                )
                .await;
        } else {
            let _ = std::fs::remove_file(&path);
            let detail = if end.detail.is_empty() {
                self.texts.recording_stopped_early
            } else {
                end.detail.as_str()
            };
            self.report(self.texts.recording_failed, detail).await;
        }
        if self.quitting {
            Flow::Exit
        } else {
            Flow::Continue
        }
    }
}

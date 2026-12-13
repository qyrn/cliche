use std::path::Path;

use ksni::menu::{CheckmarkItem, StandardItem};
use ksni::{Icon, MenuItem, ToolTip};
use tokio::sync::mpsc::UnboundedSender;

use crate::command::Command;
use cliche_shared::texts::Texts;

pub struct CaptureTray {
    pub texts: &'static Texts,
    pub commands: UnboundedSender<Command>,
    pub launch_at_login: Option<bool>,
    pub record_microphone: bool,
    pub icons: TrayIcons,
    pub recording: bool,
}

pub struct TrayIcons {
    pub idle: Vec<Icon>,
    pub recording: Vec<Icon>,
}

impl CaptureTray {
    fn send(&self, command: Command) {
        let _ = self.commands.send(command);
    }

    fn action(label: &str, command: Command) -> MenuItem<Self> {
        StandardItem {
            label: label.to_owned(),
            activate: Box::new(move |tray: &mut Self| tray.send(command.clone())),
            ..Default::default()
        }
        .into()
    }
}

impl ksni::Tray for CaptureTray {
    fn id(&self) -> String {
        "cliche".to_owned()
    }

    fn title(&self) -> String {
        "cliché".to_owned()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        if self.recording {
            self.icons.recording.clone()
        } else {
            self.icons.idle.clone()
        }
    }

    fn tool_tip(&self) -> ToolTip {
        let title = if self.recording {
            self.texts.tray_recording_tooltip
        } else {
            "cliché"
        };
        ToolTip {
            title: title.to_owned(),
            ..Default::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.send(if self.recording {
            Command::StopRecording
        } else {
            Command::ShowHistory
        });
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let texts = self.texts;
        let first = if self.recording {
            Self::action(texts.tray_stop_recording, Command::StopRecording)
        } else {
            Self::action(texts.tray_capture, Command::Capture)
        };
        let mut items = vec![
            first,
            Self::action(texts.tray_history, Command::ShowHistory),
            Self::action(texts.tray_open_folder, Command::OpenCaptures),
            Self::action(texts.tray_open_videos, Command::OpenVideos),
            MenuItem::Separator,
            CheckmarkItem {
                label: texts.tray_record_microphone.to_owned(),
                checked: self.record_microphone,
                activate: Box::new(|tray: &mut Self| {
                    tray.record_microphone = !tray.record_microphone;
                    tray.send(Command::SetRecordMicrophone(tray.record_microphone));
                }),
                ..Default::default()
            }
            .into(),
        ];
        if let Some(checked) = self.launch_at_login {
            items.push(
                CheckmarkItem {
                    label: texts.tray_launch_at_login.to_owned(),
                    checked,
                    activate: Box::new(|tray: &mut Self| {
                        let enabled = tray.launch_at_login != Some(true);
                        tray.launch_at_login = Some(enabled);
                        tray.send(Command::SetLaunchAtLogin(enabled));
                    }),
                    ..Default::default()
                }
                .into(),
            );
        }
        items.push(Self::action(texts.tray_quit, Command::Quit));
        items
    }
}

fn argb_icon(path: &Path) -> Option<Icon> {
    let decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?));
    let mut reader = decoder.read_info().ok()?;
    let mut rgba = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut rgba).ok()?;
    if frame.color_type != png::ColorType::Rgba || frame.bit_depth != png::BitDepth::Eight {
        return None;
    }
    let data = rgba[..frame.buffer_size()]
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|pixel| [pixel[3], pixel[0], pixel[1], pixel[2]])
        .collect();
    Some(Icon {
        width: frame.width as i32,
        height: frame.height as i32,
        data,
    })
}

fn icon_sizes(directory: &Path, name: &str) -> Vec<Icon> {
    [format!("{name}.png"), format!("{name}@2x.png")]
        .iter()
        .filter_map(|file| argb_icon(&directory.join(file)))
        .collect()
}

pub fn tray_icons(directory: &Path) -> TrayIcons {
    TrayIcons {
        idle: icon_sizes(directory, "tray"),
        recording: icon_sizes(directory, "tray-recording"),
    }
}

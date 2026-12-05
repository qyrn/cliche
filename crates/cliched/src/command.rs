#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Capture,
    ShowHistory,
    OpenCaptures,
    OpenVideos,
    SetLaunchAtLogin(bool),
    Quit,
}

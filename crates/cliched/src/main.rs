mod autostart;
mod command;
mod launcher;
mod notify;
mod print_key;
mod tray;

use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ksni::TrayMethods;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use zbus::fdo::{RequestNameFlags, RequestNameReply};
use zbus::{Connection, interface};

use crate::command::Command;
use crate::notify::notify;
use crate::print_key::PrintKey;
use crate::tray::{CaptureTray, tray_icons};
use cliche_shared::paths;
use cliche_shared::texts::{Texts, texts};

const BUS_NAME: &str = "io.github.qyrn.Cliche";
const OBJECT_PATH: &str = "/io/github/qyrn/Cliche";
const CAPTURE_FLAG: &str = "--capture";
const HIDDEN_FLAG: &str = "--hidden";

struct DaemonInterface {
    commands: UnboundedSender<Command>,
}

#[interface(name = "io.github.qyrn.Cliche")]
impl DaemonInterface {
    fn capture(&self) {
        let _ = self.commands.send(Command::Capture);
    }

    fn show_history(&self) {
        let _ = self.commands.send(Command::ShowHistory);
    }
}

fn launch_command(arguments: &[String]) -> Option<Command> {
    if arguments.iter().any(|argument| argument == CAPTURE_FLAG) {
        Some(Command::Capture)
    } else if arguments.iter().any(|argument| argument == HIDDEN_FLAG) {
        None
    } else {
        Some(Command::ShowHistory)
    }
}

async fn forward_to_running_instance(
    connection: &Connection,
    command: Option<Command>,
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

struct Daemon {
    connection: Connection,
    texts: &'static Texts,
    overlay_running: Arc<AtomicBool>,
}

impl Daemon {
    async fn report(&self, summary: &str, error: impl std::fmt::Display) {
        notify(&self.connection, summary, &error.to_string()).await;
    }

    async fn run(&mut self, command: Command) {
        match command {
            Command::Capture => {
                if self.overlay_running.load(Ordering::Relaxed) {
                    return;
                }
                if let Err(error) =
                    launcher::launch_watched("cliche-overlay", &self.overlay_running)
                {
                    self.report(self.texts.capture_failed, error).await;
                }
            }
            Command::ShowHistory => {
                if let Err(error) = launcher::launch("cliche-history") {
                    eprintln!("Impossible d'ouvrir l'historique : {error}");
                }
            }
            Command::OpenCaptures => open_logged(&paths::capture_directory()),
            Command::OpenVideos => open_logged(&paths::recording_directory()),
            Command::SetLaunchAtLogin(enabled) => {
                if let Err(error) = autostart::set_launch_at_login(enabled) {
                    eprintln!("Impossible de changer le lancement au démarrage : {error}");
                }
            }
            Command::Quit => {}
        }
    }
}

fn open_logged(directory: &std::path::Path) {
    if let Err(error) = launcher::open_directory(directory) {
        eprintln!("Impossible d'ouvrir {} : {error}", directory.display());
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let first_command = launch_command(&arguments);
    let connection = match Connection::session().await {
        Ok(connection) => connection,
        Err(error) => {
            eprintln!("Bus de session introuvable : {error}");
            return ExitCode::FAILURE;
        }
    };
    let (commands, mut received) = unbounded_channel();
    let interface = DaemonInterface {
        commands: commands.clone(),
    };
    if let Err(error) = connection.object_server().at(OBJECT_PATH, interface).await {
        eprintln!("Impossible d'exposer cliché sur D-Bus : {error}");
        return ExitCode::FAILURE;
    }
    let owned = connection
        .request_name_with_flags(BUS_NAME, RequestNameFlags::DoNotQueue.into())
        .await;
    if !matches!(owned, Ok(RequestNameReply::PrimaryOwner)) {
        return match forward_to_running_instance(&connection, first_command).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("cliché tourne déjà mais ne répond pas : {error}");
                ExitCode::FAILURE
            }
        };
    }

    let texts = texts();
    if let Err(error) = autostart::prepare_launch_at_login() {
        eprintln!("Impossible de préparer le lancement au démarrage : {error}");
    }
    let tray = CaptureTray {
        texts,
        commands: commands.clone(),
        launch_at_login: autostart::can_launch_at_login().then(autostart::is_launched_at_login),
        icons: tray_icons(&paths::resource_directory().join("tray")),
    };
    let tray = match tray.spawn().await {
        Ok(handle) => Some(handle),
        Err(error) => {
            eprintln!("Impossible d'afficher l'icône du tray : {error}");
            None
        }
    };

    let print_key = match PrintKey::new(&connection, texts.shortcut_name).await {
        Ok(print_key) => Some(print_key),
        Err(error) => {
            eprintln!("Impossible de joindre kglobalaccel : {error}");
            None
        }
    };
    if let Some(print_key) = &print_key {
        let listener = print_key.clone();
        let press_commands = commands.clone();
        tokio::spawn(async move {
            if let Err(error) = listener.forward_presses(press_commands).await {
                eprintln!("Impossible de surveiller la touche Impr : {error}");
            }
        });
        if !print_key.bind().await.unwrap_or(false) {
            notify(
                &connection,
                texts.print_key_taken,
                texts.print_key_taken_hint,
            )
            .await;
        }
    }

    let mut daemon = Daemon {
        connection,
        texts,
        overlay_running: Arc::default(),
    };
    if let Some(command) = first_command {
        daemon.run(command).await;
    }
    let (Ok(mut terminate), Ok(mut interrupt)) = (
        signal(SignalKind::terminate()),
        signal(SignalKind::interrupt()),
    ) else {
        return ExitCode::FAILURE;
    };
    loop {
        tokio::select! {
            Some(command) = received.recv() => {
                if command == Command::Quit {
                    break;
                }
                daemon.run(command).await;
            }
            _ = terminate.recv() => break,
            _ = interrupt.recv() => break,
        }
    }

    if let Some(print_key) = &print_key
        && let Err(error) = print_key.release().await
    {
        eprintln!("Impossible de libérer le raccourci KDE : {error}");
    }
    if let Some(tray) = tray {
        tray.shutdown().await;
    }
    ExitCode::SUCCESS
}

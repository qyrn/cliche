mod audio_output;
mod autostart;
mod bus;
mod command;
mod daemon;
mod launcher;
mod microphone;
mod notify;
mod print_key;
mod recorder;
mod recording_tools;
mod tray;

use std::process::ExitCode;

use cliche_shared::daemon_bus::{BUS_NAME, OBJECT_PATH};
use cliche_shared::paths;
use cliche_shared::texts::texts;
use ksni::TrayMethods;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::mpsc::unbounded_channel;
use zbus::Connection;
use zbus::fdo::{RequestNameFlags, RequestNameReply};

use crate::bus::{DaemonInterface, forward_to_running_instance};
use crate::command::Command;
use crate::daemon::{Daemon, Flow};
use crate::print_key::PrintKey;
use crate::tray::{CaptureTray, tray_icons};

const CAPTURE_FLAG: &str = "--capture";
const HIDDEN_FLAG: &str = "--hidden";

fn launch_command(arguments: &[String]) -> Option<Command> {
    if arguments.iter().any(|argument| argument == CAPTURE_FLAG) {
        Some(Command::Capture)
    } else if arguments.iter().any(|argument| argument == HIDDEN_FLAG) {
        None
    } else {
        Some(Command::ShowHistory)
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
        return match forward_to_running_instance(&connection, first_command.as_ref()).await {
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
        record_microphone: microphone::is_microphone_recorded(),
        recording: false,
    };
    let tray = match tray.spawn().await {
        Ok(handle) => Some(handle),
        Err(error) => {
            eprintln!("Impossible d'afficher l'icône du tray : {error}");
            None
        }
    };

    let mut daemon = Daemon::new(connection.clone(), texts, commands.clone(), tray.clone());
    let notifier = daemon.notifier.clone();
    let click_commands = commands.clone();
    tokio::spawn(async move {
        if let Err(error) = notifier.forward_clicks(click_commands).await {
            eprintln!("Impossible de suivre les clics sur les notifications : {error}");
        }
    });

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
            daemon
                .notifier
                .notify(
                    texts.print_key_taken,
                    texts.print_key_taken_hint,
                    None,
                    None,
                )
                .await;
        }
    }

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
        let flow = tokio::select! {
            Some(command) = received.recv() => daemon.run(command).await,
            _ = terminate.recv() => daemon.quit(),
            _ = interrupt.recv() => daemon.quit(),
        };
        if flow == Flow::Exit {
            break;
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

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use futures_util::StreamExt;
use tokio::sync::mpsc::UnboundedSender;
use zbus::proxy::{Builder, CacheProperties};
use zbus::zvariant::Value;
use zbus::{Connection, Proxy};

use crate::command::Command;

const DEFAULT_ACTION: &str = "default";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Click {
    ShowHistory,
    ShowFile(PathBuf),
}

#[derive(Clone)]
pub struct Notifier {
    connection: Connection,
    clicks: Arc<Mutex<HashMap<u32, Click>>>,
}

impl Notifier {
    pub fn new(connection: Connection) -> Self {
        Self {
            connection,
            clicks: Arc::default(),
        }
    }

    pub async fn notify(
        &self,
        summary: &str,
        body: &str,
        image: Option<&Path>,
        click: Option<Click>,
    ) {
        let mut hints: HashMap<&str, Value<'_>> =
            HashMap::from([("desktop-entry", Value::from("cliche"))]);
        let image_path = image.map(|path| path.to_string_lossy().into_owned());
        if let Some(path) = &image_path {
            hints.insert("image-path", Value::from(path.as_str()));
        }
        let actions: Vec<&str> = if click.is_some() {
            vec![DEFAULT_ACTION, ""]
        } else {
            Vec::new()
        };
        let reply = self
            .connection
            .call_method(
                Some("org.freedesktop.Notifications"),
                "/org/freedesktop/Notifications",
                Some("org.freedesktop.Notifications"),
                "Notify",
                &(
                    "cliché", 0u32, "cliche", summary, body, actions, hints, -1i32,
                ),
            )
            .await;
        match reply.and_then(|message| message.body().deserialize::<u32>()) {
            Ok(id) => {
                if let (Some(click), Ok(mut clicks)) = (click, self.clicks.lock()) {
                    clicks.insert(id, click);
                }
            }
            Err(error) => eprintln!("Impossible d'afficher la notification : {error}"),
        }
    }

    pub async fn forward_clicks(&self, commands: UnboundedSender<Command>) -> zbus::Result<()> {
        let notifications: Proxy<'_> = Builder::new(&self.connection)
            .destination("org.freedesktop.Notifications")?
            .path("/org/freedesktop/Notifications")?
            .interface("org.freedesktop.Notifications")?
            .cache_properties(CacheProperties::No)
            .build()
            .await?;
        let mut invoked = notifications.receive_signal("ActionInvoked").await?;
        let mut closed = notifications.receive_signal("NotificationClosed").await?;
        loop {
            tokio::select! {
                Some(message) = invoked.next() => {
                    let Ok((id, action)) = message.body().deserialize::<(u32, String)>() else { continue };
                    let click = self.clicks.lock().ok().and_then(|mut clicks| clicks.remove(&id));
                    match click {
                        Some(Click::ShowHistory) if action == DEFAULT_ACTION => { let _ = commands.send(Command::ShowHistory); }
                        Some(Click::ShowFile(path)) if action == DEFAULT_ACTION => { let _ = commands.send(Command::ShowFile(path)); }
                        _ => {}
                    }
                }
                Some(message) = closed.next() => {
                    if let (Ok((id, _)), Ok(mut clicks)) = (message.body().deserialize::<(u32, u32)>(), self.clicks.lock()) {
                        clicks.remove(&id);
                    }
                }
                else => return Ok(()),
            }
        }
    }
}

pub async fn show_in_file_manager(connection: &Connection, path: &Path) -> zbus::Result<()> {
    let uris = vec![cliche_shared::tools::file_uri(path)];
    connection
        .call_method(
            Some("org.freedesktop.FileManager1"),
            "/org/freedesktop/FileManager1",
            Some("org.freedesktop.FileManager1"),
            "ShowItems",
            &(uris, ""),
        )
        .await
        .map(drop)
}

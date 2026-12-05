use futures_util::StreamExt;
use tokio::sync::mpsc::UnboundedSender;
use zbus::proxy::{Builder, CacheProperties};
use zbus::{Connection, Proxy};

use crate::command::Command;

const COMPONENT: &str = "cliche";
const CAPTURE_ACTION: &str = "capture-region";
const QT_KEY_PRINT: i32 = 0x0100_0009;
const SET_PRESENT: u32 = 2;
const IS_DEFAULT: u32 = 8;

type ShortcutKeys = Vec<(Vec<i32>,)>;

#[derive(Clone)]
pub struct PrintKey {
    registry: Proxy<'static>,
    component: Proxy<'static>,
    action: Vec<String>,
}

async fn uncached_proxy(
    connection: &Connection,
    path: &'static str,
    interface: &'static str,
) -> zbus::Result<Proxy<'static>> {
    Builder::new(connection)
        .destination("org.kde.kglobalaccel")?
        .path(path)?
        .interface(interface)?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

impl PrintKey {
    pub async fn new(connection: &Connection, shortcut_name: &str) -> zbus::Result<Self> {
        Ok(Self {
            registry: uncached_proxy(connection, "/kglobalaccel", "org.kde.KGlobalAccel").await?,
            component: uncached_proxy(
                connection,
                "/component/cliche",
                "org.kde.kglobalaccel.Component",
            )
            .await?,
            action: vec![
                COMPONENT.to_owned(),
                CAPTURE_ACTION.to_owned(),
                "cliché".to_owned(),
                shortcut_name.to_owned(),
            ],
        })
    }

    pub async fn bind(&self) -> zbus::Result<bool> {
        let keys: ShortcutKeys = vec![(vec![QT_KEY_PRINT],)];
        self.registry
            .call_method("doRegister", &(&self.action,))
            .await?;
        self.registry
            .call_method("setShortcutKeys", &(&self.action, &keys, IS_DEFAULT))
            .await?;
        let granted: ShortcutKeys = self
            .registry
            .call("setShortcutKeys", &(&self.action, &keys, SET_PRESENT))
            .await?;
        Ok(granted
            .iter()
            .any(|(codes,)| codes.iter().any(|&code| code != 0)))
    }

    pub async fn release(&self) -> zbus::Result<()> {
        self.registry
            .call_method("setInactive", &(&self.action,))
            .await?;
        Ok(())
    }

    pub async fn forward_presses(&self, commands: UnboundedSender<Command>) -> zbus::Result<()> {
        let mut presses = self
            .component
            .receive_signal("globalShortcutPressed")
            .await?;
        let mut owners = self.registry.receive_owner_changed().await?;
        loop {
            tokio::select! {
                Some(message) = presses.next() => {
                    let pressed = message.body().deserialize::<(String, String, i64)>();
                    if pressed.is_ok_and(|(_, action, _)| action == CAPTURE_ACTION) {
                        let _ = commands.send(Command::Capture);
                    }
                }
                Some(owner) = owners.next() => {
                    if owner.is_some()
                        && let Err(error) = self.bind().await {
                            eprintln!("Impossible de réenregistrer la touche Impr : {error}");
                        }
                }
                else => return Ok(()),
            }
        }
    }
}

use std::collections::HashMap;

use zbus::Connection;
use zbus::zvariant::Value;

pub async fn notify(connection: &Connection, summary: &str, body: &str) {
    let hints: HashMap<&str, Value<'_>> = HashMap::from([("desktop-entry", Value::from("cliche"))]);
    let sent = connection
        .call_method(
            Some("org.freedesktop.Notifications"),
            "/org/freedesktop/Notifications",
            Some("org.freedesktop.Notifications"),
            "Notify",
            &(
                "cliché",
                0u32,
                "cliche",
                summary,
                body,
                Vec::<&str>::new(),
                hints,
                -1i32,
            ),
        )
        .await;
    if let Err(error) = sent {
        eprintln!("Impossible d'afficher la notification : {error}");
    }
}

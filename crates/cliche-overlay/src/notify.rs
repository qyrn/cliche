use std::collections::HashMap;
use std::path::Path;

use gtk::gio;
use gtk::glib::Variant;
use gtk::glib::prelude::*;

pub fn notify(summary: &str, body: &str, image: Option<&Path>) {
    let mut hints: HashMap<String, Variant> =
        HashMap::from([("desktop-entry".to_owned(), "cliche".to_variant())]);
    if let Some(path) = image {
        hints.insert("image-path".to_owned(), path.to_string_lossy().to_variant());
    }
    let arguments = (
        "cliché",
        0u32,
        "cliche",
        summary,
        body,
        Vec::<String>::new(),
        hints,
        -1i32,
    )
        .to_variant();
    let sent = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).and_then(|bus| {
        bus.call_sync(
            Some("org.freedesktop.Notifications"),
            "/org/freedesktop/Notifications",
            "org.freedesktop.Notifications",
            "Notify",
            Some(&arguments),
            None,
            gio::DBusCallFlags::NONE,
            -1,
            gio::Cancellable::NONE,
        )
    });
    if let Err(error) = sent {
        eprintln!("Impossible d'afficher la notification : {error}");
    }
}

use std::collections::HashMap;
use std::path::Path;

use cliche_shared::daemon_bus::{BUS_NAME, INTERFACE, OBJECT_PATH};
use gtk::gio;
use gtk::glib::Variant;
use gtk::glib::prelude::*;

fn call(
    destination: &str,
    path: &str,
    interface: &str,
    method: &str,
    arguments: &Variant,
) -> Result<Variant, gtk::glib::Error> {
    let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE)?;
    bus.call_sync(
        Some(destination),
        path,
        interface,
        method,
        Some(arguments),
        None,
        gio::DBusCallFlags::NONE,
        -1,
        gio::Cancellable::NONE,
    )
}

pub fn call_daemon(method: &str, arguments: &Variant) -> Result<(), String> {
    call(BUS_NAME, OBJECT_PATH, INTERFACE, method, arguments)
        .map(drop)
        .map_err(|error| error.to_string())
}

fn notify_directly(summary: &str, body: &str, image: &str) {
    let mut hints: HashMap<String, Variant> =
        HashMap::from([("desktop-entry".to_owned(), "cliche".to_variant())]);
    if !image.is_empty() {
        hints.insert("image-path".to_owned(), image.to_variant());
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
    let sent = call(
        "org.freedesktop.Notifications",
        "/org/freedesktop/Notifications",
        "org.freedesktop.Notifications",
        "Notify",
        &arguments,
    );
    if let Err(error) = sent {
        eprintln!("Impossible d'afficher la notification : {error}");
    }
}

pub fn notify(summary: &str, body: &str, image: Option<&Path>, click: &str) {
    let image = image
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default();
    if call_daemon(
        "Notify",
        &(summary, body, image.as_str(), click).to_variant(),
    )
    .is_err()
    {
        notify_directly(summary, body, &image);
    }
}

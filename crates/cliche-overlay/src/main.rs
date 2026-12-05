mod chrome;
mod export;
mod finish;
mod frame;
mod notify;
mod overlay;
mod personal_info;
mod placement;
mod selector;
mod view;

use std::cell::RefCell;
use std::rc::Rc;

use cliche_shared::daemon_bus::CLICK_DOES_NOTHING;
use cliche_shared::texts::texts;
use cliche_shared::window_layout::{WindowLayout, window_regions};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use crate::frame::{Grab, grab_active_screen};
use crate::notify::notify;
use crate::overlay::Overlay;

const APPLICATION_ID: &str = "io.github.qyrn.Cliche.Overlay";

fn monitor_showing(layout: &WindowLayout) -> Option<gdk::Monitor> {
    let monitors = gdk::Display::default()?.monitors();
    (0..monitors.n_items())
        .filter_map(|index| monitors.item(index)?.downcast::<gdk::Monitor>().ok())
        .find(|monitor| {
            let geometry = monitor.geometry();
            geometry.x() == layout.screen.x.round() as i32
                && geometry.y() == layout.screen.y.round() as i32
        })
}

fn open_overlay(app: &gtk::Application, grab: Grab) -> Rc<Overlay> {
    chrome::load_style();
    let window = gtk::ApplicationWindow::new(app);
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_namespace(Some("cliche"));
    window.set_exclusive_zone(-1);
    window.set_keyboard_mode(KeyboardMode::Exclusive);
    for edge in [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom] {
        window.set_anchor(edge, true);
    }
    let windows = match &grab.layout {
        Some(layout) => {
            window.set_monitor(monitor_showing(layout).as_ref());
            window_regions(layout, grab.frame.width, grab.frame.height)
        }
        None => Vec::new(),
    };
    let screen = grab.layout.as_ref().map(|layout| layout.screen);
    let overlay = Overlay::new(app, &window, grab.frame, windows, screen);
    window.present();
    overlay
}

fn main() -> glib::ExitCode {
    let grabbing = std::thread::spawn(grab_active_screen);
    let app = gtk::Application::builder()
        .application_id(APPLICATION_ID)
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let grabbing = RefCell::new(Some(grabbing));
    let opened = RefCell::new(None);
    app.connect_activate(move |app| {
        let Some(grabbing) = grabbing.take() else {
            return;
        };
        match grabbing.join() {
            Ok(Ok(grab)) => *opened.borrow_mut() = Some(open_overlay(app, grab)),
            Ok(Err(error)) => notify(texts().capture_failed, &error, None, CLICK_DOES_NOTHING),
            Err(_) => notify(texts().capture_failed, "", None, CLICK_DOES_NOTHING),
        }
    });
    app.run_with_args::<&str>(&[])
}

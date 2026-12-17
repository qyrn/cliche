mod layout;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use cliche_shared::geometry::Region;
use cliche_shared::texts::texts;
use gtk::prelude::*;
use gtk::{Align, cairo, gdk, gio, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use crate::layout::{border_around, elapsed_label, pill_position};

const APPLICATION_ID: &str = "io.github.qyrn.Cliche.Indicator";
const TICK: Duration = Duration::from_millis(250);

const STYLE: &str = r#"
window { background: transparent; }
.frame { border: 2px solid rgba(229, 72, 77, 0.85); border-radius: 3px; }
.pill {
  padding: 6px 10px 6px 9px;
  border: 1px solid #3b4045;
  border-radius: 7px;
  background: #202326;
  color: #eceae6;
  font-family: "Fira Sans", sans-serif;
  font-size: 13.5px;
}
.dot {
  min-width: 9px;
  min-height: 9px;
  border-radius: 50%;
  background: #e5484d;
  animation: breathe 1.6s ease-in-out infinite;
}
@keyframes breathe { 50% { opacity: 0.35; } }
.elapsed { font-weight: 500; font-feature-settings: "tnum"; }
.stop { color: #a1a9b1; }
.kbd {
  margin-right: 2px;
  padding: 0 5px;
  border: 1px solid alpha(currentColor, 0.35);
  border-radius: 3px;
  font-family: "Fira Sans Condensed", "Fira Sans", sans-serif;
  font-size: 11.5px;
  font-weight: 500;
}
"#;

struct Placement {
    screen_x: i32,
    screen_y: i32,
    region: Region,
}

fn parse_arguments(arguments: &[String]) -> Option<Placement> {
    let numbers: Vec<i32> = arguments
        .iter()
        .map(|argument| argument.parse().ok())
        .collect::<Option<_>>()?;
    let [screen_x, screen_y, x, y, width, height] = numbers.as_slice() else {
        return None;
    };
    Some(Placement {
        screen_x: *screen_x,
        screen_y: *screen_y,
        region: Region {
            x: *x,
            y: *y,
            width: *width,
            height: *height,
        },
    })
}

fn monitor_at(x: i32, y: i32) -> Option<gdk::Monitor> {
    let monitors = gdk::Display::default()?.monitors();
    (0..monitors.n_items())
        .filter_map(|index| monitors.item(index)?.downcast::<gdk::Monitor>().ok())
        .find(|monitor| monitor.geometry().x() == x && monitor.geometry().y() == y)
}

fn load_style() {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(STYLE);
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn styled_label(text: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.add_css_class(class);
    label
}

fn pill(elapsed: &gtk::Label) -> gtk::Box {
    let texts = texts();
    let dot = gtk::Box::builder().valign(Align::Center).build();
    dot.add_css_class("dot");
    let stop = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    stop.add_css_class("stop");
    stop.append(&styled_label(texts.key_print, "kbd"));
    stop.append(&gtk::Label::new(Some(texts.recording_stop_hint)));
    let pill = gtk::Box::builder()
        .spacing(8)
        .halign(Align::Start)
        .valign(Align::Start)
        .opacity(0.0)
        .build();
    pill.add_css_class("pill");
    pill.append(&dot);
    pill.append(elapsed);
    pill.append(&stop);
    pill
}

fn frame(border: Region) -> gtk::Box {
    let frame = gtk::Box::builder()
        .halign(Align::Start)
        .valign(Align::Start)
        .margin_start(border.x)
        .margin_top(border.y)
        .width_request(border.width)
        .height_request(border.height)
        .build();
    frame.add_css_class("frame");
    frame
}

fn place_pill(pill: &gtk::Box, region: Region, viewport: (i32, i32)) {
    let (_, width, _, _) = pill.measure(gtk::Orientation::Horizontal, -1);
    let (_, height, _, _) = pill.measure(gtk::Orientation::Vertical, width);
    let width = width - pill.margin_start();
    let height = height - pill.margin_top();
    match pill_position(region, (width, height), viewport) {
        Some((x, y)) => {
            pill.set_margin_start(x);
            pill.set_margin_top(y);
            pill.set_opacity(1.0);
        }
        None => pill.set_opacity(0.0),
    }
}

fn open(app: &gtk::Application, placement: &Placement) {
    load_style();
    let window = gtk::ApplicationWindow::new(app);
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_namespace(Some("cliche-indicator"));
    window.set_exclusive_zone(-1);
    window.set_keyboard_mode(KeyboardMode::None);
    for edge in [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom] {
        window.set_anchor(edge, true);
    }
    let monitor = monitor_at(placement.screen_x, placement.screen_y);
    window.set_monitor(monitor.as_ref());
    window.set_can_target(false);

    let region = placement.region;
    let screen_size = monitor.map_or((region.right(), region.bottom()), |monitor| {
        (monitor.geometry().width(), monitor.geometry().height())
    });
    let elapsed = styled_label(&elapsed_label(0), "elapsed");
    let pill = pill(&elapsed);
    let layers = gtk::Overlay::new();
    layers.set_child(Some(&gtk::Box::new(gtk::Orientation::Horizontal, 0)));
    let border = border_around(region, screen_size);
    if let Some(border) = border {
        layers.add_overlay(&frame(border));
    }
    layers.add_overlay(&pill);
    window.set_child(Some(&layers));
    place_pill(&pill, region, screen_size);
    if border.is_none() && pill.opacity() == 0.0 {
        window.destroy();
        return;
    }
    window.connect_realize(|window| {
        if let Some(surface) = window.surface() {
            surface.set_input_region(Some(&cairo::Region::create()));
        }
    });

    let started = Instant::now();
    glib::timeout_add_local(TICK, move || {
        elapsed.set_label(&elapsed_label(started.elapsed().as_secs()));
        place_pill(&pill, region, (layers.width(), layers.height()));
        glib::ControlFlow::Continue
    });
    window.present();
}

fn main() -> glib::ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let Some(placement) = parse_arguments(&arguments) else {
        eprintln!("Usage : cliche-indicator <écran x> <écran y> <x> <y> <largeur> <hauteur>");
        return glib::ExitCode::FAILURE;
    };
    let app = gtk::Application::builder()
        .application_id(APPLICATION_ID)
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    let placement = Rc::new(placement);
    let opened = RefCell::new(false);
    app.connect_activate(move |app| {
        if !opened.replace(true) {
            open(app, &placement);
        }
    });
    app.run_with_args::<&str>(&[])
}

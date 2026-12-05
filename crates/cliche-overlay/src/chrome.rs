use cliche_shared::texts::Texts;
use gtk::prelude::*;
use gtk::{Align, gdk};

const STYLE: &str = r#"
window { background: transparent; }
.floating, .hint, .actions { font-family: "Fira Sans", sans-serif; color: #eceae6; }
.readout {
  padding: 2px 7px;
  border-radius: 3px;
  background: rgba(24, 26, 28, 0.9);
  color: #f2c230;
  font-family: "Fira Sans Condensed", "Fira Sans", sans-serif;
  font-size: 13px;
  font-weight: 500;
  font-feature-settings: "tnum";
}
.loupe-label {
  padding: 1px 6px;
  border-radius: 3px;
  background: rgba(24, 26, 28, 0.9);
  color: #a1a9b1;
  font-family: "Fira Sans Condensed", "Fira Sans", sans-serif;
  font-size: 12px;
  font-feature-settings: "tnum";
}
.actions {
  padding: 4px;
  border: 1px solid #3b4045;
  border-radius: 7px;
  background: #202326;
}
.actions button {
  padding: 7px 10px;
  min-height: 0;
  border: none;
  border-radius: 4px;
  background: transparent;
  box-shadow: none;
  color: #eceae6;
  font-size: 13.5px;
}
.actions button:hover { background: #2c3034; }
.actions button.primary { background: #f2c230; color: #1f1a08; font-weight: 500; }
.actions button.primary:hover { background: #f4cb4f; }
.actions button.pressed { background: #2c3034; color: #f2c230; }
.kbd {
  margin-left: 6px;
  padding: 0 5px;
  border: 1px solid alpha(currentColor, 0.35);
  border-radius: 3px;
  font-family: "Fira Sans Condensed", "Fira Sans", sans-serif;
  font-size: 11.5px;
  font-weight: 500;
  opacity: 0.8;
}
.hint {
  margin-bottom: 32px;
  padding: 9px 16px;
  border: 1px solid #3b4045;
  border-radius: 7px;
  background: rgba(32, 35, 38, 0.94);
  font-size: 14px;
}
.hint .status { color: #f2c230; font-size: 13px; }
.hint .legend { color: #a1a9b1; font-size: 13px; }
.hint .legend .kbd { margin: 0 5px 0 0; }
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Copy,
    ReadText,
    Record,
    Blur,
    Dismiss,
}

pub struct Chrome {
    pub size_readout: gtk::Label,
    pub loupe_label: gtk::Label,
    pub actions: gtk::Box,
    pub blur_button: gtk::Button,
    pub aim_hint: gtk::Box,
    pub blur_hint: gtk::Box,
    pub blur_status: gtk::Label,
}

fn floating_label(class: &str) -> gtk::Label {
    let label = gtk::Label::builder()
        .halign(Align::Start)
        .valign(Align::Start)
        .can_target(false)
        .visible(false)
        .build();
    label.add_css_class(class);
    label
}

fn key_label(key: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(key));
    label.add_css_class("kbd");
    label
}

fn legend(key: &str, meaning: &str) -> gtk::Box {
    let legend = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    legend.add_css_class("legend");
    legend.append(&key_label(key));
    legend.append(&gtk::Label::new(Some(meaning)));
    legend
}

fn hint_bar(message: &str) -> gtk::Box {
    let bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(18)
        .halign(Align::Center)
        .valign(Align::End)
        .can_target(false)
        .build();
    bar.add_css_class("hint");
    bar.append(&gtk::Label::new(Some(message)));
    bar
}

fn action_button(label: &str, key: &str) -> gtk::Button {
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    content.append(&gtk::Label::new(Some(label)));
    content.append(&key_label(key));
    gtk::Button::builder()
        .child(&content)
        .focusable(false)
        .build()
}

pub fn load_style() {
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

impl Chrome {
    pub fn new(texts: &Texts, on_action: impl Fn(Action) + Clone + 'static) -> Self {
        let actions = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(2)
            .halign(Align::Start)
            .valign(Align::Start)
            .visible(false)
            .build();
        actions.add_css_class("actions");
        let buttons = [
            (texts.copy, texts.key_enter, Action::Copy),
            (texts.copy_text, "T", Action::ReadText),
            (texts.record, "R", Action::Record),
            (texts.blur, "B", Action::Blur),
            (texts.cancel, texts.key_escape, Action::Dismiss),
        ];
        let mut blur_button = None;
        for (label, key, action) in buttons {
            let button = action_button(label, key);
            if action == Action::Copy {
                button.add_css_class("primary");
            }
            if action == Action::Blur {
                blur_button = Some(button.clone());
            }
            let on_action = on_action.clone();
            button.connect_clicked(move |_| on_action(action));
            actions.append(&button);
        }

        let aim_hint = hint_bar(texts.aim_hint);
        aim_hint.append(&legend(texts.key_enter, texts.whole_screen));
        aim_hint.append(&legend(texts.key_escape, texts.cancel_hint));

        let blur_hint = hint_bar(texts.blur_hint);
        blur_hint.set_visible(false);
        let blur_status = gtk::Label::new(None);
        blur_status.add_css_class("status");
        blur_status.set_visible(false);
        blur_hint.append(&blur_status);
        blur_hint.append(&legend("Ctrl+Z", texts.remove_last_blur));
        blur_hint.append(&legend("B", texts.finish_blur));

        Self {
            size_readout: floating_label("readout"),
            loupe_label: floating_label("loupe-label"),
            actions,
            blur_button: blur_button.unwrap_or_default(),
            aim_hint,
            blur_hint,
            blur_status,
        }
    }

    pub fn attach_to(&self, overlay: &gtk::Overlay) {
        for widget in [
            self.size_readout.upcast_ref::<gtk::Widget>(),
            self.loupe_label.upcast_ref(),
            self.aim_hint.upcast_ref(),
            self.blur_hint.upcast_ref(),
            self.actions.upcast_ref(),
        ] {
            overlay.add_overlay(widget);
        }
    }

    pub fn set_blur_status(&self, status: &str) {
        self.blur_status.set_label(status);
        self.blur_status.set_visible(!status.is_empty());
    }
}

pub fn natural_size(widget: &impl IsA<gtk::Widget>) -> (f32, f32) {
    let horizontal_margins = widget.margin_start() + widget.margin_end();
    let vertical_margins = widget.margin_top() + widget.margin_bottom();
    let (_, width, _, _) = widget.measure(gtk::Orientation::Horizontal, -1);
    let (_, height, _, _) = widget.measure(gtk::Orientation::Vertical, width);
    (
        (width - horizontal_margins) as f32,
        (height - vertical_margins) as f32,
    )
}

pub fn place(widget: &impl IsA<gtk::Widget>, left: f32, top: f32) {
    widget.set_margin_start(left.round().max(0.0) as i32);
    widget.set_margin_top(top.round().max(0.0) as i32);
}

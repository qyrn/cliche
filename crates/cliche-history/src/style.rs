use gtk::gdk;

const STYLE: &str = r#"
window.history {
  background: #202326;
  color: #eceae6;
  font-family: "Fira Sans", sans-serif;
  font-size: 14px;
}
.masthead { padding: 18px 28px 14px; border-bottom: 1px solid #33383d; }
.masthead .title {
  font-family: "Fira Sans Condensed", "Fira Sans", sans-serif;
  font-size: 24px;
  font-weight: 600;
  letter-spacing: -0.24px;
}
.count { color: #a1a9b1; font-feature-settings: "tnum"; }
entry.search {
  min-width: 320px;
  min-height: 0;
  padding: 6px 10px;
  border: 1px solid #4b5157;
  border-radius: 5px;
  background: #16181a;
  color: #eceae6;
  box-shadow: none;
  outline: none;
}
entry.search:focus-within { outline: 2px solid #f2c230; outline-offset: 1px; }
entry.search image { color: #a1a9b1; }
button.outlined {
  padding: 6px 12px;
  min-height: 0;
  border: 1px solid #4b5157;
  border-radius: 5px;
  background: none;
  box-shadow: none;
  color: #eceae6;
}
button.outlined:hover { background: #2c3034; }
button:focus-visible { outline: 2px solid #f2c230; outline-offset: 2px; }
scrolledwindow.sheet, listview.sheet { background: #202326; }
listview.sheet > row { padding: 0 28px; background: none; }
listview.sheet > row:hover, listview.sheet > row:selected { background: none; }
.day {
  padding: 18px 0 10px;
  font-family: "Fira Sans Condensed", "Fira Sans", sans-serif;
  font-size: 17px;
  font-weight: 500;
}
.frames { margin-bottom: 18px; }
button.shot {
  padding: 0;
  min-height: 0;
  border: 1px solid #33383d;
  border-radius: 3px;
  background: #16181a;
  box-shadow: none;
}
button.shot:hover { border-color: #4b5157; }
.capture.copied button.shot { border-color: #f2c230; box-shadow: 0 0 0 1px #f2c230; }
.copied-mark {
  margin: 6px;
  padding: 1px 7px;
  border-radius: 3px;
  background: #f2c230;
  color: #1f1a08;
  font-family: "Fira Sans Condensed", "Fira Sans", sans-serif;
  font-size: 12.5px;
  font-weight: 600;
}
.caption {
  padding-top: 6px;
  font-family: "Fira Sans Condensed", "Fira Sans", sans-serif;
  font-size: 13px;
}
.caption .time { color: #a1a9b1; font-feature-settings: "tnum"; }
.tools { opacity: 0.55; transition: opacity 120ms ease-out; }
.capture:hover .tools, .capture:focus-within .tools { opacity: 1; }
.tools button {
  padding: 1px 6px;
  min-height: 0;
  min-width: 0;
  border: none;
  border-radius: 3px;
  background: none;
  box-shadow: none;
  color: #eceae6;
}
.tools button:hover { background: #2c3034; }
.tools button.trash:hover { color: #ef7d6f; }
.message { padding: 48px 28px 0; color: #a1a9b1; font-size: 15px; }
.footer { padding: 7px 28px; border-top: 1px solid #33383d; }
.status { color: #a1a9b1; font-size: 13px; }
"#;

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

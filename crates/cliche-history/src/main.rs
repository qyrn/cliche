mod actions;
mod captures;
mod dates;
mod history;
mod lazy_thumbnail;
mod rows;
mod search;
mod style;
mod text_index;
mod texture_cache;
mod thumbnails;

use std::cell::RefCell;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;

use crate::history::History;

const APPLICATION_ID: &str = "io.github.qyrn.Cliche.History";

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id(APPLICATION_ID)
        .build();
    let opened: RefCell<Option<Rc<History>>> = RefCell::new(None);
    app.connect_activate(move |app| {
        if let Some(history) = opened.borrow().as_ref() {
            history.present();
            return;
        }
        style::load_style();
        let history = History::new(app);
        history.present();
        opened.replace(Some(history));
    });
    app.run_with_args::<&str>(&[])
}

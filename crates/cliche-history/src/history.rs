use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use cliche_shared::paths::{app_config_directory, capture_directory, thumbnail_directory};
use cliche_shared::texts::{Texts, texts};
use cliche_shared::tools::file_uri;
use gtk::prelude::*;
use gtk::{Align, gdk, gio, glib};

use crate::actions::{copy_image, copy_text, read_capture_text};
use crate::captures::{CaptureEntry, list_captures};
use crate::dates::{day_label, time_label};
use crate::lazy_thumbnail::LazyThumbnail;
use crate::rows::{Row, columns_for, rows_by_local_day};
use crate::search::{contains_all_words, search_words};
use crate::text_index::TextIndex;
use crate::texture_cache::TextureCache;
use crate::thumbnails::{forget_stale_thumbnails, thumbnail_of};

const SHEET_PADDING: i32 = 28;
const MINIMUM_CELL_WIDTH: i32 = 210;
const COLUMN_GAP: i32 = 14;
const CELL_BORDER: i32 = 2;
const COPIED_MARK_DURATION: Duration = Duration::from_millis(1600);
const SAVE_DELAY: Duration = Duration::from_secs(2);
const REFRESH_DELAY: Duration = Duration::from_millis(400);
const TEXT_PREVIEW_LENGTH: usize = 90;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Layout {
    width: i32,
    columns: usize,
    thumbnail_height: i32,
}

impl Layout {
    fn for_width(width: i32) -> Self {
        let inner = (width - SHEET_PADDING * 2).max(MINIMUM_CELL_WIDTH);
        let columns = columns_for(inner, MINIMUM_CELL_WIDTH, COLUMN_GAP);
        let cell_width = (inner - COLUMN_GAP * (columns as i32 - 1)) / columns as i32;
        Self {
            width,
            columns,
            thumbnail_height: cell_width * 10 / 16 - CELL_BORDER,
        }
    }
}

type WaitingThumbnail = (String, Rc<CaptureEntry>, glib::WeakRef<LazyThumbnail>);

struct Widgets {
    window: gtk::ApplicationWindow,
    rows: gio::ListStore,
    count: gtk::Label,
    search: gtk::SearchEntry,
    message: gtk::Label,
    stack: gtk::Stack,
    status: gtk::Label,
}

pub struct History {
    texts: &'static Texts,
    widgets: Widgets,
    thumbnails: PathBuf,
    entries: RefCell<Vec<Rc<CaptureEntry>>>,
    shown: RefCell<(Layout, Vec<String>)>,
    layout: Cell<Layout>,
    index: RefCell<TextIndex>,
    queue: RefCell<VecDeque<Rc<CaptureEntry>>>,
    reading: Cell<bool>,
    save_pending: Cell<bool>,
    refresh_pending: Cell<bool>,
    textures: RefCell<TextureCache>,
    waiting_thumbnails: RefCell<Vec<WaitingThumbnail>>,
    loading_thumbnails: Cell<bool>,
    monitor: RefCell<Option<gio::FileMonitor>>,
}

fn preview_of(text: &str) -> String {
    let single_line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if single_line.chars().count() <= TEXT_PREVIEW_LENGTH {
        return single_line;
    }
    let cut: String = single_line.chars().take(TEXT_PREVIEW_LENGTH).collect();
    format!("{cut}…")
}

fn labelled(text: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::builder().label(text).xalign(0.0).build();
    label.add_css_class(class);
    label
}

fn tool_button(label: &str, class: &str) -> gtk::Button {
    let button = gtk::Button::with_label(label);
    button.add_css_class(class);
    button
}

impl History {
    pub fn new(app: &gtk::Application) -> Rc<Self> {
        let texts = texts();
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("cliché")
            .default_width(1080)
            .default_height(720)
            .build();
        window.add_css_class("history");

        let masthead = gtk::Box::new(gtk::Orientation::Horizontal, 14);
        masthead.add_css_class("masthead");
        let title = labelled("cliché", "title");
        let count = labelled("", "count");
        count.set_hexpand(true);
        count.set_valign(Align::Baseline);
        title.set_valign(Align::Baseline);
        let search = gtk::SearchEntry::builder()
            .placeholder_text(texts.search_placeholder)
            .build();
        search.add_css_class("search");
        search.set_valign(Align::Center);
        let open_folder = tool_button(texts.open_folder, "outlined");
        open_folder.set_valign(Align::Center);
        for widget in [
            title.upcast_ref::<gtk::Widget>(),
            count.upcast_ref(),
            search.upcast_ref(),
            open_folder.upcast_ref(),
        ] {
            masthead.append(widget);
        }

        let rows = gio::ListStore::new::<glib::BoxedAnyObject>();
        let factory = gtk::SignalListItemFactory::new();
        let list = gtk::ListView::new(
            Some(gtk::NoSelection::new(Some(rows.clone()))),
            Some(factory.clone()),
        );
        list.add_css_class("sheet");
        let scroller = gtk::ScrolledWindow::builder()
            .child(&list)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        scroller.add_css_class("sheet");
        let message = gtk::Label::builder()
            .wrap(true)
            .max_width_chars(60)
            .xalign(0.0)
            .valign(Align::Start)
            .halign(Align::Start)
            .build();
        message.add_css_class("message");
        let stack = gtk::Stack::new();
        stack.add_named(&scroller, Some("list"));
        stack.add_named(&message, Some("message"));

        let status = labelled(texts.history_tip, "status");
        status.set_ellipsize(gtk::pango::EllipsizeMode::End);
        let footer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        footer.add_css_class("footer");
        footer.append(&status);

        let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
        page.append(&masthead);
        page.append(&stack);
        page.append(&footer);
        window.set_child(Some(&page));

        let history = Rc::new(Self {
            texts,
            widgets: Widgets {
                window,
                rows,
                count,
                search,
                message,
                stack,
                status,
            },
            thumbnails: thumbnail_directory(),
            entries: RefCell::default(),
            shown: RefCell::default(),
            layout: Cell::default(),
            index: RefCell::new(TextIndex::open(
                app_config_directory().join("text-index.json"),
            )),
            queue: RefCell::default(),
            reading: Cell::new(false),
            save_pending: Cell::new(false),
            refresh_pending: Cell::new(false),
            textures: RefCell::default(),
            waiting_thumbnails: RefCell::default(),
            loading_thumbnails: Cell::new(false),
            monitor: RefCell::default(),
        });
        history.connect_rows(&factory);
        history.connect_controls(&scroller, &open_folder);
        history.watch_folder();
        history
    }

    pub fn present(self: &Rc<Self>) {
        self.widgets.window.present();
        GtkWindowExt::set_focus(&self.widgets.window, None::<&gtk::Widget>);
        self.refresh();
    }

    fn set_status(&self, message: &str) {
        self.widgets.status.set_label(message);
    }

    fn failure(&self, prefix: &str, detail: &str) {
        self.set_status(&(self.texts.with_detail)(prefix, detail));
    }

    fn connect_rows(self: &Rc<Self>, factory: &gtk::SignalListItemFactory) {
        factory.connect_setup(|_, item| {
            let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
                return;
            };
            item.set_activatable(false);
            item.set_focusable(false);
            item.set_child(Some(&gtk::Box::new(gtk::Orientation::Vertical, 0)));
        });
        let weak = Rc::downgrade(self);
        factory.connect_bind(move |_, item| {
            let Some(history) = weak.upgrade() else {
                return;
            };
            let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
                return;
            };
            let (Some(container), Some(row)) = (
                item.child().and_downcast::<gtk::Box>(),
                item.item().and_downcast::<glib::BoxedAnyObject>(),
            ) else {
                return;
            };
            history.fill_row(&container, &row.borrow::<Row>());
        });
        factory.connect_unbind(|_, item| {
            let Some(container) = item
                .downcast_ref::<gtk::ListItem>()
                .and_then(|item| item.child().and_downcast::<gtk::Box>())
            else {
                return;
            };
            while let Some(child) = container.first_child() {
                container.remove(&child);
            }
        });
    }

    fn connect_controls(
        self: &Rc<Self>,
        scroller: &gtk::ScrolledWindow,
        open_folder: &gtk::Button,
    ) {
        let weak = Rc::downgrade(self);
        scroller.add_tick_callback(move |scroller, _| {
            if let Some(history) = weak.upgrade() {
                history.follow_width(scroller.width());
            }
            glib::ControlFlow::Continue
        });
        let weak = Rc::downgrade(self);
        self.widgets.search.connect_search_changed(move |_| {
            if let Some(history) = weak.upgrade() {
                history.show_rows();
            }
        });
        self.widgets
            .search
            .connect_stop_search(|search| search.set_text(""));
        let weak = Rc::downgrade(self);
        open_folder.connect_clicked(move |_| {
            let Some(history) = weak.upgrade() else {
                return;
            };
            let directory = capture_directory();
            let opened = std::fs::create_dir_all(&directory)
                .map_err(|error| error.to_string())
                .and_then(|()| {
                    gio::AppInfo::launch_default_for_uri(
                        &file_uri(&directory),
                        None::<&gio::AppLaunchContext>,
                    )
                    .map_err(|error| error.to_string())
                });
            if let Err(error) = opened {
                history.failure(history.texts.cannot_open_folder, &error);
            }
        });
        let search = self.widgets.search.clone();
        let shortcuts = gtk::ShortcutController::new();
        shortcuts.set_scope(gtk::ShortcutScope::Managed);
        shortcuts.add_shortcut(gtk::Shortcut::new(
            gtk::ShortcutTrigger::parse_string("<Control>f"),
            Some(gtk::CallbackAction::new(move |_, _| {
                search.grab_focus();
                glib::Propagation::Stop
            })),
        ));
        self.widgets.window.add_controller(shortcuts);
        let weak = Rc::downgrade(self);
        self.widgets.window.connect_is_active_notify(move |window| {
            if let Some(history) = weak.upgrade().filter(|_| window.is_active()) {
                history.refresh();
            }
        });
    }

    fn watch_folder(self: &Rc<Self>) {
        let directory = gio::File::for_path(capture_directory());
        let Ok(monitor) =
            directory.monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE)
        else {
            return;
        };
        let weak = Rc::downgrade(self);
        monitor.connect_changed(move |_, _, _, _| {
            if let Some(history) = weak.upgrade() {
                history.schedule_refresh();
            }
        });
        self.monitor.replace(Some(monitor));
    }

    fn schedule_refresh(self: &Rc<Self>) {
        if self.refresh_pending.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        glib::timeout_add_local_once(REFRESH_DELAY, move || {
            if let Some(history) = weak.upgrade() {
                history.refresh_pending.set(false);
                history.refresh();
            }
        });
    }

    fn follow_width(self: &Rc<Self>, width: i32) {
        if width <= 0 || width == self.layout.get().width {
            return;
        }
        self.layout.set(Layout::for_width(width));
        self.show_rows();
    }

    pub fn refresh(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let thumbnails = self.thumbnails.clone();
        glib::spawn_future_local(async move {
            let listed = gio::spawn_blocking(move || {
                let entries = list_captures(&capture_directory()).unwrap_or_default();
                forget_stale_thumbnails(&thumbnails, &entries);
                entries
            })
            .await;
            let (Some(history), Ok(entries)) = (weak.upgrade(), listed) else {
                return;
            };
            history.index.borrow_mut().keep_only(&entries);
            history
                .entries
                .replace(entries.into_iter().map(Rc::new).collect());
            history.queue_unread();
            history.show_rows();
        });
    }

    fn queue_unread(self: &Rc<Self>) {
        {
            let index = self.index.borrow();
            let mut queue = self.queue.borrow_mut();
            let unread: Vec<Rc<CaptureEntry>> = self
                .entries
                .borrow()
                .iter()
                .filter(|entry| {
                    index.text_of(entry).is_none()
                        && !queue.iter().any(|queued| queued.name == entry.name)
                })
                .cloned()
                .collect();
            queue.extend(unread);
        }
        self.read_queue();
    }

    fn read_queue(self: &Rc<Self>) {
        if self.reading.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            loop {
                let Some(history) = weak.upgrade() else {
                    return;
                };
                let Some(entry) = history.queue.borrow_mut().pop_front() else {
                    break;
                };
                drop(history);
                let path = entry.path.clone();
                let read =
                    gio::spawn_blocking(move || (read_capture_text(&path), path.exists())).await;
                let Some(history) = weak.upgrade() else {
                    return;
                };
                match read {
                    Ok((Ok(text), _)) => {
                        history.index.borrow_mut().remember(&entry, text);
                        history.schedule_save();
                    }
                    Ok((Err(_), false)) => {}
                    Ok((Err(error), true)) => {
                        eprintln!("Lecture du texte des captures arrêtée : {error}");
                        history.queue.borrow_mut().clear();
                    }
                    Err(_) => history.queue.borrow_mut().clear(),
                }
                history.after_reading();
            }
            if let Some(history) = weak.upgrade() {
                history.reading.set(false);
                history.after_reading();
            }
        });
    }

    fn after_reading(self: &Rc<Self>) {
        if search_words(&self.widgets.search.text()).is_empty() {
            self.update_count(self.entries.borrow().len());
        } else {
            self.show_rows();
        }
    }

    fn schedule_save(self: &Rc<Self>) {
        if self.save_pending.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        glib::timeout_add_local_once(SAVE_DELAY, move || {
            if let Some(history) = weak.upgrade() {
                history.save_pending.set(false);
                if let Err(error) = history.index.borrow().save() {
                    eprintln!("Impossible d'enregistrer le texte des captures : {error}");
                }
            }
        });
    }

    fn matching_entries(&self) -> Vec<Rc<CaptureEntry>> {
        let words = search_words(&self.widgets.search.text());
        let index = self.index.borrow();
        self.entries
            .borrow()
            .iter()
            .filter(|entry| {
                words.is_empty()
                    || contains_all_words(index.text_of(entry).unwrap_or_default(), &words)
            })
            .cloned()
            .collect()
    }

    fn show_rows(self: &Rc<Self>) {
        let layout = self.layout.get();
        let matching = self.matching_entries();
        self.update_count(matching.len());
        if layout.columns == 0 {
            return;
        }
        let signature = (
            layout,
            matching.iter().map(|entry| entry.key()).collect::<Vec<_>>(),
        );
        if *self.shown.borrow() == signature {
            return;
        }
        self.shown.replace(signature);
        let objects: Vec<glib::BoxedAnyObject> = rows_by_local_day(&matching, layout.columns)
            .into_iter()
            .map(glib::BoxedAnyObject::new)
            .collect();
        self.widgets
            .rows
            .splice(0, self.widgets.rows.n_items(), &objects);
    }

    fn update_count(&self, matches: usize) {
        let texts = self.texts;
        let total = self.entries.borrow().len();
        let remaining = self.queue.borrow().len();
        let query = self.widgets.search.text();
        let searching = !search_words(&query).is_empty();
        let shown = if searching {
            (texts.match_count)(matches, total)
        } else {
            (texts.capture_count)(total)
        };
        let count = if remaining > 0 {
            (texts.still_to_read)(&shown, remaining)
        } else {
            shown
        };
        self.widgets.count.set_label(&count);
        let message = if total == 0 {
            Some(texts.empty_history.to_owned())
        } else if searching && matches == 0 {
            let still_reading = if remaining > 0 {
                (texts.no_match_still_reading)(remaining)
            } else {
                String::new()
            };
            Some(format!("{}{still_reading}", (texts.no_match)(query.trim())))
        } else {
            None
        };
        match message {
            Some(message) => {
                self.widgets.message.set_label(&message);
                self.widgets.stack.set_visible_child_name("message");
            }
            None => self.widgets.stack.set_visible_child_name("list"),
        }
    }

    fn fill_row(self: &Rc<Self>, container: &gtk::Box, row: &Row) {
        match row {
            Row::Day(taken_at) => {
                container.append(&labelled(&day_label(*taken_at, self.texts), "day"))
            }
            Row::Frames(frames) => {
                let layout = self.layout.get();
                let line = gtk::Box::builder()
                    .spacing(COLUMN_GAP)
                    .homogeneous(true)
                    .build();
                line.add_css_class("frames");
                for entry in frames {
                    line.append(&self.frame_cell(entry, layout.thumbnail_height));
                }
                for _ in frames.len()..layout.columns {
                    line.append(&gtk::Box::new(gtk::Orientation::Vertical, 0));
                }
                container.append(&line);
            }
        }
    }

    fn frame_cell(self: &Rc<Self>, entry: &Rc<CaptureEntry>, thumbnail_height: i32) -> gtk::Box {
        let texts = self.texts;
        let picture = gtk::Picture::builder()
            .content_fit(gtk::ContentFit::Contain)
            .can_shrink(true)
            .height_request(thumbnail_height)
            .build();
        let mark = gtk::Label::builder()
            .label(texts.copied_mark)
            .halign(Align::Start)
            .valign(Align::Start)
            .visible(false)
            .build();
        mark.add_css_class("copied-mark");
        let layers = gtk::Overlay::builder().child(&picture).build();
        layers.add_overlay(&mark);
        let shot = gtk::Button::builder().child(&layers).build();
        shot.add_css_class("shot");
        shot.set_cursor_from_name(Some("copy"));

        let caption = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        caption.add_css_class("caption");
        let time = labelled(&time_label(entry.taken_at), "time");
        time.set_hexpand(true);
        let tools = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        tools.add_css_class("tools");
        let text_button = tool_button(texts.tool_text, "text");
        let open_button = tool_button(texts.tool_open, "open");
        let trash_button = tool_button(texts.tool_trash, "trash");
        for button in [&text_button, &open_button, &trash_button] {
            tools.append(button);
        }
        caption.append(&time);
        caption.append(&tools);

        let cell = gtk::Box::new(gtk::Orientation::Vertical, 0);
        cell.add_css_class("capture");
        cell.append(&shot);
        cell.append(&caption);

        let weak = Rc::downgrade(self);
        let on = move |action: fn(&Rc<History>, &Rc<CaptureEntry>, &gtk::Box, &gtk::Label),
                       entry: &Rc<CaptureEntry>,
                       cell: &gtk::Box,
                       mark: &gtk::Label| {
            let (weak, entry, cell, mark) = (
                weak.clone(),
                Rc::clone(entry),
                cell.downgrade(),
                mark.downgrade(),
            );
            move || {
                if let (Some(history), Some(cell), Some(mark)) =
                    (weak.upgrade(), cell.upgrade(), mark.upgrade())
                {
                    action(&history, &entry, &cell, &mark);
                }
            }
        };
        let copy = on(History::copy_image, entry, &cell, &mark);
        shot.connect_clicked(move |_| copy());
        let read = on(History::copy_text, entry, &cell, &mark);
        text_button.connect_clicked(move |_| read());
        let open = on(History::open_capture, entry, &cell, &mark);
        open_button.connect_clicked(move |_| open());
        let trash = on(History::trash_capture, entry, &cell, &mark);
        trash_button.connect_clicked(move |_| trash());

        let double_click = gtk::GestureClick::new();
        double_click.set_propagation_phase(gtk::PropagationPhase::Capture);
        let open = on(History::open_capture, entry, &cell, &mark);
        double_click.connect_pressed(move |_, presses, _, _| {
            if presses == 2 {
                open();
            }
        });
        shot.add_controller(double_click);

        let keys = gtk::EventControllerKey::new();
        let read = on(History::copy_text, entry, &cell, &mark);
        let trash = on(History::trash_capture, entry, &cell, &mark);
        keys.connect_key_pressed(move |_, key, _, modifiers| {
            if modifiers.intersects(gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK) {
                return glib::Propagation::Proceed;
            }
            match key.to_lower() {
                gdk::Key::Delete => trash(),
                gdk::Key::t => read(),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        cell.add_controller(keys);

        let drag = gtk::DragSource::new();
        drag.set_actions(gdk::DragAction::COPY);
        let file = gio::File::for_path(&entry.path);
        drag.connect_prepare(move |_, _, _| {
            Some(gdk::ContentProvider::for_value(
                &gdk::FileList::from_array(std::slice::from_ref(&file)).to_value(),
            ))
        });
        let dragged = picture.downgrade();
        drag.connect_drag_begin(move |source, _| {
            if let Some(paintable) = dragged.upgrade().and_then(|picture| picture.paintable()) {
                source.set_icon(Some(&paintable), 0, 0);
            }
        });
        shot.add_controller(drag);

        self.show_thumbnail(&picture, entry);
        cell
    }

    fn show_thumbnail(self: &Rc<Self>, picture: &gtk::Picture, entry: &Rc<CaptureEntry>) {
        let cached = self.textures.borrow().get(&entry.key());
        let weak = Rc::downgrade(self);
        let entry = Rc::clone(entry);
        let thumbnail =
            LazyThumbnail::new(move |thumbnail| weak.upgrade()?.texture_for(&entry, thumbnail));
        if let Some(texture) = cached {
            thumbnail.loaded(&texture);
        }
        picture.set_paintable(Some(&thumbnail));
    }

    fn texture_for(
        self: &Rc<Self>,
        entry: &Rc<CaptureEntry>,
        thumbnail: &LazyThumbnail,
    ) -> Option<gdk::Texture> {
        let key = entry.key();
        if let Some(texture) = self.textures.borrow().get(&key) {
            if !thumbnail.knows_size() {
                let thumbnail = thumbnail.downgrade();
                let sized = texture.clone();
                glib::idle_add_local_once(move || {
                    if let Some(thumbnail) = thumbnail.upgrade() {
                        thumbnail.loaded(&sized);
                    }
                });
            }
            return Some(texture);
        }
        let mut waiting = self.waiting_thumbnails.borrow_mut();
        if !waiting
            .iter()
            .any(|(waiting_key, _, _)| *waiting_key == key)
        {
            waiting.push((key, Rc::clone(entry), thumbnail.downgrade()));
        }
        drop(waiting);
        self.load_thumbnails();
        None
    }

    fn load_thumbnails(self: &Rc<Self>) {
        if self.loading_thumbnails.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            loop {
                let Some(history) = weak.upgrade() else {
                    return;
                };
                let Some((key, entry, thumbnail)) = history.waiting_thumbnails.borrow_mut().pop()
                else {
                    history.loading_thumbnails.set(false);
                    return;
                };
                let Some(thumbnail) = thumbnail.upgrade() else {
                    continue;
                };
                let directory = history.thumbnails.clone();
                drop(history);
                let source = CaptureEntry::clone(&entry);
                let loaded = gio::spawn_blocking(move || {
                    let path = thumbnail_of(&directory, &source)?;
                    gdk::Texture::from_filename(path).map_err(|error| error.to_string())
                })
                .await;
                let Some(history) = weak.upgrade() else {
                    return;
                };
                if let Ok(Ok(texture)) = loaded {
                    history.textures.borrow_mut().insert(key, texture.clone());
                    thumbnail.loaded(&texture);
                }
            }
        });
    }

    fn copy_image(self: &Rc<Self>, entry: &Rc<CaptureEntry>, cell: &gtk::Box, mark: &gtk::Label) {
        let weak = Rc::downgrade(self);
        let path = entry.path.clone();
        let (cell, mark) = (cell.clone(), mark.clone());
        glib::spawn_future_local(async move {
            let copied = gio::spawn_blocking(move || copy_image(&path))
                .await
                .unwrap_or_else(|_| Err(String::new()));
            let Some(history) = weak.upgrade() else {
                return;
            };
            match copied {
                Ok(()) => {
                    cell.add_css_class("copied");
                    mark.set_visible(true);
                    glib::timeout_add_local_once(COPIED_MARK_DURATION, move || {
                        cell.remove_css_class("copied");
                        mark.set_visible(false);
                    });
                    history.set_status(history.texts.image_copied);
                }
                Err(error) => history.failure(history.texts.cannot_copy_image, &error),
            }
        });
    }

    fn copy_text(self: &Rc<Self>, entry: &Rc<CaptureEntry>, _cell: &gtk::Box, _mark: &gtk::Label) {
        self.set_status(self.texts.reading_text);
        let known = self.index.borrow().text_of(entry).map(str::to_owned);
        let weak = Rc::downgrade(self);
        let entry = Rc::clone(entry);
        let path = entry.path.clone();
        glib::spawn_future_local(async move {
            let read = gio::spawn_blocking(move || {
                let text = match known {
                    Some(text) => text,
                    None => read_capture_text(&path)?,
                };
                if !text.is_empty() {
                    copy_text(&text)?;
                }
                Ok::<_, String>(text)
            })
            .await
            .unwrap_or_else(|_| Err(String::new()));
            let Some(history) = weak.upgrade() else {
                return;
            };
            match read {
                Ok(text) => {
                    let status = if text.is_empty() {
                        history.texts.no_text_in_capture.to_owned()
                    } else {
                        (history.texts.text_copied_preview)(&preview_of(&text))
                    };
                    history.set_status(&status);
                    history.index.borrow_mut().remember(&entry, text);
                    history.schedule_save();
                }
                Err(error) => history.failure(history.texts.text_reading_failed, &error),
            }
        });
    }

    fn open_capture(
        self: &Rc<Self>,
        entry: &Rc<CaptureEntry>,
        _cell: &gtk::Box,
        _mark: &gtk::Label,
    ) {
        if let Err(error) = gio::AppInfo::launch_default_for_uri(
            &file_uri(&entry.path),
            None::<&gio::AppLaunchContext>,
        ) {
            self.failure(self.texts.cannot_open_capture, &error.to_string());
        }
    }

    fn trash_capture(
        self: &Rc<Self>,
        entry: &Rc<CaptureEntry>,
        _cell: &gtk::Box,
        _mark: &gtk::Label,
    ) {
        let weak = Rc::downgrade(self);
        let name = entry.name.clone();
        let file = gio::File::for_path(&entry.path);
        glib::spawn_future_local(async move {
            let trashed = file.trash_future(glib::Priority::DEFAULT).await;
            let Some(history) = weak.upgrade() else {
                return;
            };
            match trashed {
                Ok(()) => {
                    history
                        .entries
                        .borrow_mut()
                        .retain(|entry| entry.name != name);
                    history.show_rows();
                    history.set_status(history.texts.moved_to_trash);
                }
                Err(error) => history.failure(history.texts.cannot_trash, &error.to_string()),
            }
        });
    }
}

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use cliche_shared::geometry::{Arrow, Bounds, Point, Region};
use cliche_shared::ocr::recognize_words;
use cliche_shared::texts::{Texts, texts};
use cliche_shared::window_layout::LogicalRect;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};

use crate::chrome::{Action, Chrome, natural_size, place};
use crate::export::{blurred_pixels, crop_rgb};
use crate::finish::{Finish, finish};
use crate::frame::Frame;
use crate::personal_info::personal_info_areas;
use crate::placement::{Area, Size, action_bar_position, loupe_position, size_readout_position};
use crate::selector::Selector;
use crate::view::{LOUPE_SIZE, LoupeSpot, ShadeView};

const GRAB_MARGIN: f64 = 9.0;
const FAST_NUDGE_PIXELS: i32 = 10;
const LOUPE_LABEL_GAP: f32 = 4.0;

#[derive(Default)]
struct Detection {
    pending: bool,
    queued: Option<Finish>,
}

pub struct Overlay {
    app: gtk::Application,
    window: gtk::ApplicationWindow,
    view: ShadeView,
    chrome: Chrome,
    frame: Arc<Frame>,
    screen: Option<LogicalRect>,
    selector: RefCell<Selector>,
    pointer: Cell<Option<(f64, f64)>>,
    detection: RefCell<Detection>,
    finishing: Cell<bool>,
    texts: &'static Texts,
}

fn texture_of(pixels: Vec<u8>, frame: &Frame) -> gdk::Texture {
    let bytes = glib::Bytes::from_owned(pixels);
    gdk::MemoryTexture::new(
        frame.width,
        frame.height,
        gdk::MemoryFormat::R8g8b8x8,
        &bytes,
        frame.width as usize * 4,
    )
    .upcast()
}

impl Overlay {
    pub fn new(
        app: &gtk::Application,
        window: &gtk::ApplicationWindow,
        frame: Frame,
        windows: Vec<Region>,
        screen: Option<LogicalRect>,
    ) -> Rc<Self> {
        let bounds = Bounds {
            width: frame.width,
            height: frame.height,
        };
        let overlay = Rc::new_cyclic(|weak: &std::rc::Weak<Self>| {
            let weak = weak.clone();
            let chrome = Chrome::new(texts(), move |action| {
                if let Some(overlay) = weak.upgrade() {
                    overlay.act(action);
                }
            });
            Self {
                app: app.clone(),
                window: window.clone(),
                view: ShadeView::default(),
                chrome,
                frame: Arc::new(frame),
                screen,
                selector: RefCell::new(Selector::new(bounds, windows)),
                pointer: Cell::new(None),
                detection: RefCell::default(),
                finishing: Cell::new(false),
                texts: texts(),
            }
        });
        let layers = gtk::Overlay::new();
        layers.set_child(Some(&overlay.view));
        overlay.chrome.attach_to(&layers);
        window.set_child(Some(&layers));
        overlay.view.update(|scene| {
            scene.frame = bounds;
            scene.texture = Some(texture_of(overlay.frame.pixels.clone(), &overlay.frame));
        });
        overlay.view.set_cursor_from_name(Some("crosshair"));
        overlay.connect_pointer();
        overlay.connect_keys();
        overlay.view.connect_resized({
            let overlay = Rc::downgrade(&overlay);
            move || {
                let overlay = overlay.clone();
                glib::idle_add_local_once(move || {
                    if let Some(overlay) = overlay.upgrade() {
                        overlay.refresh();
                    }
                });
            }
        });
        overlay
    }

    fn pixels_per_logical(&self) -> f64 {
        let width = self.view.width();
        if width > 0 {
            f64::from(self.frame.width) / f64::from(width)
        } else {
            1.0
        }
    }

    fn frame_point(&self, x: f64, y: f64) -> Point {
        let scale = self.pixels_per_logical();
        Point {
            x: x * scale,
            y: y * scale,
        }
    }

    fn grab_margin(&self) -> f64 {
        GRAB_MARGIN * self.pixels_per_logical()
    }

    fn logical_area(&self, region: Region) -> Area {
        let scale = self.pixels_per_logical() as f32;
        Area {
            left: region.x as f32 / scale,
            top: region.y as f32 / scale,
            width: region.width as f32 / scale,
            height: region.height as f32 / scale,
        }
    }

    fn viewport(&self) -> Size {
        Size {
            width: self.view.width() as f32,
            height: self.view.height() as f32,
        }
    }

    fn connect_pointer(self: &Rc<Self>) {
        let drag = gtk::GestureDrag::new();
        drag.set_button(gdk::BUTTON_PRIMARY);
        drag.connect_drag_begin(glib::clone!(
            #[weak(rename_to = overlay)]
            self,
            move |_, x, y| {
                let point = overlay.frame_point(x, y);
                let margin = overlay.grab_margin();
                overlay.selector.borrow_mut().press(point, margin);
                overlay.pointer.set(Some((x, y)));
                overlay.refresh();
            }
        ));
        drag.connect_drag_update(glib::clone!(
            #[weak(rename_to = overlay)]
            self,
            move |gesture, dx, dy| {
                let Some((x, y)) = gesture.start_point() else {
                    return;
                };
                overlay
                    .selector
                    .borrow_mut()
                    .drag(overlay.frame_point(x + dx, y + dy));
                overlay.pointer.set(Some((x + dx, y + dy)));
                overlay.refresh();
            }
        ));
        drag.connect_drag_end(glib::clone!(
            #[weak(rename_to = overlay)]
            self,
            move |gesture, dx, dy| {
                let Some((x, y)) = gesture.start_point() else {
                    return;
                };
                let blurred = overlay
                    .selector
                    .borrow_mut()
                    .release(overlay.frame_point(x + dx, y + dy));
                if blurred {
                    overlay.repaint_blurs();
                }
                overlay.refresh();
            }
        ));
        self.view.add_controller(drag);

        let motion = gtk::EventControllerMotion::new();
        motion.connect_motion(glib::clone!(
            #[weak(rename_to = overlay)]
            self,
            move |_, x, y| {
                let point = overlay.frame_point(x, y);
                overlay.pointer.set(Some((x, y)));
                overlay.selector.borrow_mut().hover(point);
                let cursor = overlay
                    .selector
                    .borrow()
                    .cursor_at(point, overlay.grab_margin());
                overlay.view.set_cursor_from_name(Some(cursor));
                overlay.refresh();
            }
        ));
        motion.connect_leave(glib::clone!(
            #[weak(rename_to = overlay)]
            self,
            move |_| {
                overlay.pointer.set(None);
                overlay.refresh();
            }
        ));
        self.view.add_controller(motion);

        let clicks = gtk::GestureClick::new();
        clicks.set_button(0);
        clicks.connect_pressed(glib::clone!(
            #[weak(rename_to = overlay)]
            self,
            move |gesture, presses, x, y| {
                if gesture.current_button() == gdk::BUTTON_SECONDARY {
                    overlay.app.quit();
                } else if presses == 2
                    && overlay
                        .selector
                        .borrow()
                        .is_inside_selection(overlay.frame_point(x, y))
                {
                    overlay.act(Action::Copy);
                }
            }
        ));
        self.view.add_controller(clicks);
    }

    fn connect_keys(self: &Rc<Self>) {
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = overlay)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, modifiers| overlay.press_key(key, modifiers)
        ));
        self.window.add_controller(keys);
    }

    fn press_key(
        self: &Rc<Self>,
        key: gdk::Key,
        modifiers: gdk::ModifierType,
    ) -> glib::Propagation {
        let control = modifiers.contains(gdk::ModifierType::CONTROL_MASK);
        let plain = !control && !modifiers.contains(gdk::ModifierType::ALT_MASK);
        let letter = key.to_lower();
        let arrow = match key {
            gdk::Key::Left => Some(Arrow::Left),
            gdk::Key::Right => Some(Arrow::Right),
            gdk::Key::Up => Some(Arrow::Up),
            gdk::Key::Down => Some(Arrow::Down),
            _ => None,
        };
        if key == gdk::Key::Escape {
            self.act(Action::Dismiss);
        } else if matches!(key, gdk::Key::Return | gdk::Key::KP_Enter)
            || (control && letter == gdk::Key::c)
        {
            self.act(Action::Copy);
        } else if plain && letter == gdk::Key::t {
            self.act(Action::ReadText);
        } else if plain && letter == gdk::Key::r {
            self.act(Action::Record);
        } else if plain && letter == gdk::Key::b {
            self.act(Action::Blur);
        } else if control && letter == gdk::Key::z {
            if self.selector.borrow_mut().remove_last_blur() {
                self.repaint_blurs();
            }
        } else if let Some(arrow) = arrow {
            let step = if control { FAST_NUDGE_PIXELS } else { 1 };
            let resize = modifiers.contains(gdk::ModifierType::SHIFT_MASK);
            if self.selector.borrow_mut().nudge(arrow, step, resize) {
                self.refresh();
            }
        } else {
            return glib::Propagation::Proceed;
        }
        glib::Propagation::Stop
    }

    fn act(self: &Rc<Self>, action: Action) {
        match action {
            Action::Copy => self.finish_with(Finish::Copy),
            Action::ReadText => self.finish_with(Finish::ReadText),
            Action::Record => self.finish_with(Finish::Record),
            Action::Blur => self.toggle_blurring(),
            Action::Dismiss => self.app.quit(),
        }
    }

    fn toggle_blurring(self: &Rc<Self>) {
        let zone = self.selector.borrow_mut().toggle_blurring();
        if let Some(zone) = zone {
            self.scan_for_personal_info(zone);
        }
        self.refresh();
    }

    fn scan_for_personal_info(self: &Rc<Self>, zone: Region) {
        self.chrome
            .set_blur_status(self.texts.searching_personal_info);
        self.detection.borrow_mut().pending = true;
        let frame = Arc::clone(&self.frame);
        let overlay = Rc::clone(self);
        glib::spawn_future_local(async move {
            let scanned = gio::spawn_blocking(move || {
                let image = crop_rgb(&frame.pixels, frame.width, zone);
                recognize_words(&image).map(|words| personal_info_areas(&words, zone))
            })
            .await;
            match scanned {
                Ok(Ok(areas)) => {
                    overlay.selector.borrow_mut().add_blurs(&areas);
                    overlay
                        .chrome
                        .set_blur_status(&(overlay.texts.personal_info_blurred)(areas.len()));
                    overlay.repaint_blurs();
                }
                _ => overlay
                    .chrome
                    .set_blur_status(overlay.texts.personal_info_failed),
            }
            let queued = {
                let mut detection = overlay.detection.borrow_mut();
                detection.pending = false;
                detection.queued.take()
            };
            if let Some(queued) = queued {
                overlay.finish_with(queued);
            }
        });
    }

    fn repaint_blurs(&self) {
        let pixels = blurred_pixels(&self.frame, self.selector.borrow().blurs());
        let texture = texture_of(pixels, &self.frame);
        self.view.update(|scene| scene.texture = Some(texture));
    }

    fn finish_with(self: &Rc<Self>, kind: Finish) {
        if self.finishing.get() {
            return;
        }
        {
            let mut detection = self.detection.borrow_mut();
            if detection.pending {
                detection.queued = Some(kind);
                return;
            }
        }
        self.finishing.set(true);
        let (region, blurs) = {
            let selector = self.selector.borrow();
            (selector.export_region(), selector.blurs().to_vec())
        };
        self.window.set_visible(false);
        let frame = Arc::clone(&self.frame);
        let screen = self.screen;
        let app = self.app.clone();
        let hold = app.hold();
        glib::spawn_future_local(async move {
            let _ = gio::spawn_blocking(move || finish(kind, &frame, region, &blurs, screen)).await;
            drop(hold);
            app.quit();
        });
    }

    fn loupe_spot(&self) -> Option<LoupeSpot> {
        let (x, y) = self.pointer.get()?;
        if !self.selector.borrow().wants_loupe() {
            return None;
        }
        let point = self.frame_point(x, y);
        let pixel_x = (point.x.floor() as i32).clamp(0, self.frame.width - 1);
        let pixel_y = (point.y.floor() as i32).clamp(0, self.frame.height - 1);
        self.chrome
            .loupe_label
            .set_label(&format!("{pixel_x}, {pixel_y}"));
        let (label_width, label_height) = natural_size(&self.chrome.loupe_label);
        let box_size = Size {
            width: LOUPE_SIZE.max(label_width),
            height: LOUPE_SIZE + LOUPE_LABEL_GAP + label_height,
        };
        let (left, top) = loupe_position((x as f32, y as f32), box_size, self.viewport());
        let loupe_left = left + (box_size.width - LOUPE_SIZE) / 2.0;
        place(
            &self.chrome.loupe_label,
            left + (box_size.width - label_width) / 2.0,
            top + LOUPE_SIZE + LOUPE_LABEL_GAP,
        );
        Some(LoupeSpot {
            pixel_x,
            pixel_y,
            left: loupe_left,
            top,
        })
    }

    fn refresh(&self) {
        let loupe = self.loupe_spot();
        self.chrome.loupe_label.set_visible(loupe.is_some());
        let selector = self.selector.borrow();
        self.view.update(|scene| {
            scene.highlighted = selector.highlighted();
            scene.handles = selector.selection().is_some();
            scene.blur_draft = selector.blur_draft();
            scene.loupe = loupe;
        });
        self.chrome.aim_hint.set_visible(selector.shows_aim_hint());
        self.chrome.blur_hint.set_visible(selector.is_blurring());
        if selector.is_blurring() {
            self.chrome.blur_button.add_css_class("pressed");
        } else {
            self.chrome.blur_button.remove_css_class("pressed");
        }
        match selector.highlighted() {
            Some(measured) => {
                let readout = &self.chrome.size_readout;
                readout.set_label(&format!("{} × {}", measured.width, measured.height));
                let (width, height) = natural_size(readout);
                let (left, top) =
                    size_readout_position(self.logical_area(measured), Size { width, height });
                place(readout, left, top);
                readout.set_visible(true);
            }
            None => self.chrome.size_readout.set_visible(false),
        }
        match selector.selection().filter(|_| selector.shows_actions()) {
            Some(selection) => {
                let actions = &self.chrome.actions;
                let (width, height) = natural_size(actions);
                let (left, top) = action_bar_position(
                    self.logical_area(selection),
                    Size { width, height },
                    self.viewport(),
                );
                place(actions, left, top);
                actions.set_visible(true);
            }
            None => self.chrome.actions.set_visible(false),
        }
    }
}

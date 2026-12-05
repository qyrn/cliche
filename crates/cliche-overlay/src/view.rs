use std::cell::RefCell;

use cliche_shared::geometry::{Bounds, Region};
use gtk::glib;
use gtk::glib::subclass::prelude::*;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, graphene, gsk};

pub const LOUPE_SIZE: f32 = 120.0;
const LOUPE_SAMPLE_PIXELS: i32 = 15;
const LOUPE_RADIUS: f32 = 4.0;
const OUTLINE_WIDTH: f32 = 1.5;
const HANDLE_SIZE: f32 = 7.0;

const DIM: gdk::RGBA = gdk::RGBA::new(12.0 / 255.0, 14.0 / 255.0, 16.0 / 255.0, 0.55);
const PENCIL: gdk::RGBA = gdk::RGBA::new(242.0 / 255.0, 194.0 / 255.0, 48.0 / 255.0, 1.0);
const OUTLINE: gdk::RGBA = gdk::RGBA::new(10.0 / 255.0, 10.0 / 255.0, 10.0 / 255.0, 0.7);
const LOUPE_BACKDROP: gdk::RGBA = gdk::RGBA::new(22.0 / 255.0, 24.0 / 255.0, 26.0 / 255.0, 1.0);
const LOUPE_BORDER: gdk::RGBA = gdk::RGBA::new(59.0 / 255.0, 64.0 / 255.0, 69.0 / 255.0, 1.0);
const CROSSHAIR: gdk::RGBA = gdk::RGBA::new(242.0 / 255.0, 194.0 / 255.0, 48.0 / 255.0, 0.22);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoupeSpot {
    pub pixel_x: i32,
    pub pixel_y: i32,
    pub left: f32,
    pub top: f32,
}

#[derive(Default)]
pub struct Scene {
    pub texture: Option<gdk::Texture>,
    pub frame: Bounds,
    pub highlighted: Option<Region>,
    pub handles: bool,
    pub blur_draft: Option<Region>,
    pub loupe: Option<LoupeSpot>,
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct ShadeView {
        pub scene: RefCell<Scene>,
        pub on_resize: RefCell<Option<Box<dyn Fn()>>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ShadeView {
        const NAME: &'static str = "ClicheShadeView";
        type Type = super::ShadeView;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for ShadeView {}

    impl WidgetImpl for ShadeView {
        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            self.parent_size_allocate(width, height, baseline);
            if let Some(on_resize) = self.on_resize.borrow().as_ref() {
                on_resize();
            }
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let width = widget.width() as f32;
            let height = widget.height() as f32;
            let scene = self.scene.borrow();
            let Some(texture) = &scene.texture else {
                return;
            };
            if scene.frame.width <= 0 || width <= 0.0 {
                return;
            }
            let painter = Painter {
                snapshot,
                scale: width / scene.frame.width as f32,
            };
            snapshot.append_texture(texture, &graphene::Rect::new(0.0, 0.0, width, height));
            painter.shade(width, height, scene.highlighted, scene.handles);
            if let Some(draft) = scene.blur_draft {
                painter.dashed(draft);
            }
            if let Some(spot) = scene.loupe {
                painter.loupe(texture, scene.frame, spot);
            }
        }
    }
}

glib::wrapper! {
    pub struct ShadeView(ObjectSubclass<imp::ShadeView>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for ShadeView {
    fn default() -> Self {
        glib::Object::builder()
            .property("hexpand", true)
            .property("vexpand", true)
            .build()
    }
}

impl ShadeView {
    pub fn connect_resized(&self, on_resize: impl Fn() + 'static) {
        self.imp().on_resize.replace(Some(Box::new(on_resize)));
    }

    pub fn update(&self, change: impl FnOnce(&mut Scene)) {
        change(&mut self.imp().scene.borrow_mut());
        self.queue_draw();
    }
}

struct Painter<'a> {
    snapshot: &'a gtk::Snapshot,
    scale: f32,
}

impl Painter<'_> {
    fn rect(&self, region: Region) -> graphene::Rect {
        graphene::Rect::new(
            region.x as f32 * self.scale,
            region.y as f32 * self.scale,
            region.width as f32 * self.scale,
            region.height as f32 * self.scale,
        )
    }

    fn fill(&self, color: &gdk::RGBA, left: f32, top: f32, width: f32, height: f32) {
        if width > 0.0 && height > 0.0 {
            self.snapshot
                .append_color(color, &graphene::Rect::new(left, top, width, height));
        }
    }

    fn frame_around(&self, inner: &graphene::Rect, thickness: f32, color: &gdk::RGBA) {
        let left = inner.x() - thickness;
        let top = inner.y() - thickness;
        let outer_width = inner.width() + thickness * 2.0;
        self.fill(color, left, top, outer_width, thickness);
        self.fill(
            color,
            left,
            inner.y() + inner.height(),
            outer_width,
            thickness,
        );
        self.fill(color, left, inner.y(), thickness, inner.height());
        self.fill(
            color,
            inner.x() + inner.width(),
            inner.y(),
            thickness,
            inner.height(),
        );
    }

    fn shade(&self, width: f32, height: f32, highlighted: Option<Region>, handles: bool) {
        let Some(region) = highlighted else {
            self.fill(&DIM, 0.0, 0.0, width, height);
            return;
        };
        let hole = self.rect(region);
        let hole_bottom = hole.y() + hole.height();
        let hole_right = hole.x() + hole.width();
        self.fill(&DIM, 0.0, 0.0, width, hole.y());
        self.fill(&DIM, 0.0, hole_bottom, width, height - hole_bottom);
        self.fill(&DIM, 0.0, hole.y(), hole.x(), hole.height());
        self.fill(
            &DIM,
            hole_right,
            hole.y(),
            width - hole_right,
            hole.height(),
        );
        self.frame_around(&hole, OUTLINE_WIDTH, &PENCIL);
        self.frame_around(&hole.inset_r(-OUTLINE_WIDTH, -OUTLINE_WIDTH), 1.0, &OUTLINE);
        if handles {
            self.handles(&hole);
        }
    }

    fn handles(&self, hole: &graphene::Rect) {
        let corners = [
            (hole.x(), hole.y()),
            (hole.x() + hole.width(), hole.y()),
            (hole.x(), hole.y() + hole.height()),
            (hole.x() + hole.width(), hole.y() + hole.height()),
        ];
        for (x, y) in corners {
            let left = x - HANDLE_SIZE / 2.0;
            let top = y - HANDLE_SIZE / 2.0;
            self.fill(
                &OUTLINE,
                left - 1.0,
                top - 1.0,
                HANDLE_SIZE + 2.0,
                HANDLE_SIZE + 2.0,
            );
            self.fill(&PENCIL, left, top, HANDLE_SIZE, HANDLE_SIZE);
        }
    }

    fn dashed(&self, draft: Region) {
        let builder = gsk::PathBuilder::new();
        builder.add_rect(&self.rect(draft));
        let stroke = gsk::Stroke::new(OUTLINE_WIDTH);
        stroke.set_dash(&[5.0, 5.0]);
        self.snapshot
            .append_stroke(&builder.to_path(), &stroke, &PENCIL);
    }

    fn loupe(&self, texture: &gdk::Texture, frame: Bounds, spot: LoupeSpot) {
        let bounds = graphene::Rect::new(spot.left, spot.top, LOUPE_SIZE, LOUPE_SIZE);
        let cell = LOUPE_SIZE / LOUPE_SAMPLE_PIXELS as f32;
        let half = LOUPE_SAMPLE_PIXELS / 2;
        let center = half as f32 * cell;
        self.snapshot
            .push_rounded_clip(&gsk::RoundedRect::from_rect(bounds, LOUPE_RADIUS));
        self.snapshot.append_color(&LOUPE_BACKDROP, &bounds);
        let origin_x = spot.left - (spot.pixel_x - half) as f32 * cell;
        let origin_y = spot.top - (spot.pixel_y - half) as f32 * cell;
        self.snapshot.append_scaled_texture(
            texture,
            gsk::ScalingFilter::Nearest,
            &graphene::Rect::new(
                origin_x,
                origin_y,
                frame.width as f32 * cell,
                frame.height as f32 * cell,
            ),
        );
        self.fill(&CROSSHAIR, spot.left, spot.top + center, LOUPE_SIZE, cell);
        self.fill(&CROSSHAIR, spot.left + center, spot.top, cell, LOUPE_SIZE);
        let line = (cell / 6.0).round().max(1.0);
        let target = graphene::Rect::new(
            spot.left + center + line,
            spot.top + center + line,
            cell - 2.0 * line,
            cell - 2.0 * line,
        );
        self.frame_around(&target, line, &PENCIL);
        self.snapshot.pop();
        self.frame_around(&bounds.inset_r(1.0, 1.0), 1.0, &LOUPE_BORDER);
    }
}

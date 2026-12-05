use std::cell::{Cell, RefCell};

use gtk::gdk;
use gtk::glib;
use gtk::glib::subclass::prelude::*;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

type TextureSource = Box<dyn Fn(&LazyThumbnail) -> Option<gdk::Texture>>;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct LazyThumbnail {
        pub source: RefCell<Option<TextureSource>>,
        pub size: Cell<(i32, i32)>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for LazyThumbnail {
        const NAME: &'static str = "ClicheLazyThumbnail";
        type Type = super::LazyThumbnail;
        type Interfaces = (gdk::Paintable,);
    }

    impl ObjectImpl for LazyThumbnail {}

    impl PaintableImpl for LazyThumbnail {
        fn intrinsic_width(&self) -> i32 {
            self.size.get().0
        }

        fn intrinsic_height(&self) -> i32 {
            self.size.get().1
        }

        fn snapshot(&self, snapshot: &gdk::Snapshot, width: f64, height: f64) {
            let texture = self
                .source
                .borrow()
                .as_ref()
                .and_then(|source| source(&self.obj()));
            if let Some(texture) = texture {
                texture.snapshot(snapshot, width, height);
            }
        }
    }
}

glib::wrapper! {
    pub struct LazyThumbnail(ObjectSubclass<imp::LazyThumbnail>) @implements gdk::Paintable;
}

impl LazyThumbnail {
    pub fn new(source: impl Fn(&LazyThumbnail) -> Option<gdk::Texture> + 'static) -> Self {
        let thumbnail: Self = glib::Object::new();
        thumbnail.imp().source.replace(Some(Box::new(source)));
        thumbnail
    }

    pub fn knows_size(&self) -> bool {
        self.imp().size.get() != (0, 0)
    }

    pub fn loaded(&self, texture: &gdk::Texture) {
        let size = (texture.width(), texture.height());
        if self.imp().size.replace(size) != size {
            self.invalidate_size();
        }
        self.invalidate_contents();
    }
}

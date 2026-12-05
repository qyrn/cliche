use std::collections::{HashMap, VecDeque};

use gtk::gdk;

const KEPT_TEXTURES: usize = 72;

#[derive(Default)]
pub struct TextureCache {
    textures: HashMap<String, gdk::Texture>,
    order: VecDeque<String>,
}

impl TextureCache {
    pub fn get(&self, key: &str) -> Option<gdk::Texture> {
        self.textures.get(key).cloned()
    }

    pub fn insert(&mut self, key: String, texture: gdk::Texture) {
        if self.textures.insert(key.clone(), texture).is_none() {
            self.order.push_back(key);
        }
        while self.order.len() > KEPT_TEXTURES {
            if let Some(oldest) = self.order.pop_front() {
                self.textures.remove(&oldest);
            }
        }
    }
}

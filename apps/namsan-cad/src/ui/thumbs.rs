//! Thumbnail textures of the recent list, loaded lazily from the stored PNGs.

use std::collections::HashMap;

use egui::{ColorImage, Context, TextureHandle, TextureOptions};

use crate::recent::Entry;
use crate::store::Store;

#[derive(Default)]
pub struct Thumbs {
    /// `None`: tried and failed (do not retry every frame).
    loaded: HashMap<String, Option<TextureHandle>>,
}

impl Thumbs {
    /// Forget everything (thumbnails changed on disk).
    pub fn clear(&mut self) {
        self.loaded.clear();
    }

    /// The texture of `e`'s thumbnail, loading it on first use.
    pub fn get(&mut self, ctx: &Context, store: &Store, e: &Entry) -> Option<&TextureHandle> {
        if !e.has_thumb {
            return None;
        }
        self.loaded
            .entry(e.id.clone())
            .or_insert_with(|| {
                let bytes = std::fs::read(store.thumb_path(e)).ok()?;
                let r = cadcraft_io::raster::decode(&bytes).ok()?;
                let size = [r.width() as usize, r.height() as usize];
                Some(ctx.load_texture(format!("thumb-{}", e.id), ColorImage::from_rgba_unmultiplied(size, r.rgba()), TextureOptions::LINEAR))
            })
            .as_ref()
    }
}

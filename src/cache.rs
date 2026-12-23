use image::DynamicImage;
use lru::LruCache;
use std::num::NonZeroUsize;
use std::sync::Arc;

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
pub struct Key {
    pub page: usize,
    pub scale: u32, // percent
    pub rotation: u16,
    pub dark: bool,
}

fn size_of(img: &DynamicImage) -> usize {
    (img.width() as usize).checked_mul(img.height() as usize).and_then(|p| p.checked_mul(4)).unwrap_or(usize::MAX)
}

// byte-bounded lru raster cache
pub struct Cache {
    cap_bytes: usize,
    bytes: usize,
    map: LruCache<Key, Arc<DynamicImage>>
}

impl Cache {
    pub fn new(mib: usize) -> Self {
        Self {
            cap_bytes: mib * 1024 * 1024,
            bytes: 0,
            map: LruCache::new(NonZeroUsize::new(64).unwrap())
        }
    }

    pub fn get(&mut self, key: &Key) -> Option<Arc<DynamicImage>> {
        self.map.get(key).cloned()
    }

    pub fn put(&mut self, key: Key, img: Arc<DynamicImage>) {
        let n = size_of(&img);
        if n > self.cap_bytes {
            return; // if single page larger than budget then don't cache
        }
        if let Some(old) = self.map.put(key, img) {
            self.bytes = self.bytes.saturating_sub(size_of(&old));
        }
        self.bytes += n;
        while self.bytes > self.cap_bytes {
            match self.map.pop_lru() {
                Some((_, evicted)) => self.bytes = self.bytes.saturating_sub(size_of(&evicted)),
                None => break
            }
        }
    }
}
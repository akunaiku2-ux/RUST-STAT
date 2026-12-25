use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::RasterImage;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CacheStats {
    pub hits: u64,
    pub misses: u64,
    pub insertions: u64,
    pub evictions: u64,
    pub rejected_oversized: u64,
    pub entries: usize,
    pub bytes: usize,
    pub capacity_bytes: usize,
}

struct Entry {
    image: Arc<RasterImage>,
    bytes: usize,
}

struct State<K> {
    entries: HashMap<K, Entry>,
    lru: VecDeque<K>,
    bytes: usize,
    hits: u64,
    misses: u64,
    insertions: u64,
    evictions: u64,
    rejected_oversized: u64,
}

/// A small mutex-protected LRU cache for device-rendered RGBA images.
///
/// Keys are supplied by the owner and must include every input that changes pixels, including tint,
/// geometry, asset revision, and mirror direction. The cache does not pretend to measure speed.
pub struct RasterCache<K> {
    capacity_bytes: usize,
    state: Mutex<State<K>>,
}

impl<K: Eq + Hash + Clone> RasterCache<K> {
    pub fn new(capacity_bytes: usize) -> Self {
        Self {
            capacity_bytes,
            state: Mutex::new(State {
                entries: HashMap::new(),
                lru: VecDeque::new(),
                bytes: 0,
                hits: 0,
                misses: 0,
                insertions: 0,
                evictions: 0,
                rejected_oversized: 0,
            }),
        }
    }

    pub fn get(&self, key: &K) -> Option<Arc<RasterImage>> {
        let mut state = self.lock();
        let image = state.entries.get(key).map(|entry| Arc::clone(&entry.image));
        if let Some(image) = image {
            state.hits += 1;
            touch(&mut state.lru, key);
            Some(image)
        } else {
            state.misses += 1;
            None
        }
    }

    /// Inserts an image and returns shared ownership, whether or not it fitted in the cache.
    pub fn insert(&self, key: K, image: RasterImage) -> Arc<RasterImage> {
        let image = Arc::new(image);
        let image_bytes = image.pixels().len();
        let mut state = self.lock();
        if let Some(previous) = state.entries.remove(&key) {
            state.bytes -= previous.bytes;
            remove_key(&mut state.lru, &key);
        }
        if image_bytes > self.capacity_bytes {
            state.rejected_oversized += 1;
            return image;
        }
        while state.bytes + image_bytes > self.capacity_bytes && !state.lru.is_empty() {
            if let Some(oldest) = state.lru.pop_front() {
                if let Some(removed) = state.entries.remove(&oldest) {
                    state.bytes -= removed.bytes;
                    state.evictions += 1;
                }
            }
        }
        state.bytes += image_bytes;
        state.insertions += 1;
        state.lru.push_back(key.clone());
        state.entries.insert(
            key,
            Entry {
                image: Arc::clone(&image),
                bytes: image_bytes,
            },
        );
        image
    }

    pub fn clear(&self) {
        let mut state = self.lock();
        state.entries.clear();
        state.lru.clear();
        state.bytes = 0;
    }

    pub fn stats(&self) -> CacheStats {
        let state = self.lock();
        CacheStats {
            hits: state.hits,
            misses: state.misses,
            insertions: state.insertions,
            evictions: state.evictions,
            rejected_oversized: state.rejected_oversized,
            entries: state.entries.len(),
            bytes: state.bytes,
            capacity_bytes: self.capacity_bytes,
        }
    }

    fn lock(&self) -> MutexGuard<'_, State<K>> {
        self.state.lock().unwrap_or_else(|error| error.into_inner())
    }
}

fn touch<K: Eq + Clone>(lru: &mut VecDeque<K>, key: &K) {
    remove_key(lru, key);
    lru.push_back(key.clone());
}

fn remove_key<K: Eq>(lru: &mut VecDeque<K>, key: &K) {
    if let Some(index) = lru.iter().position(|candidate| candidate == key) {
        lru.remove(index);
    }
}

#[cfg(test)]
mod tests {
    use super::RasterCache;
    use crate::{RasterImage, Rgba};

    fn image(value: u8) -> RasterImage {
        RasterImage::solid(2, 2, Rgba::opaque(value, 0, 0)).unwrap()
    }

    #[test]
    fn hits_and_lru_eviction_are_observable() {
        let cache = RasterCache::new(32);
        cache.insert(1, image(1));
        cache.insert(2, image(2));
        assert_eq!(cache.get(&1).unwrap().pixel(0, 0).unwrap().r, 1);
        cache.insert(3, image(3));
        assert!(cache.get(&2).is_none());
        assert!(cache.get(&1).is_some());
        let stats = cache.stats();
        assert_eq!(stats.entries, 2);
        assert_eq!(stats.bytes, 32);
        assert_eq!(stats.evictions, 1);
        assert!(stats.hits >= 2);
        assert!(stats.misses >= 1);
    }

    #[test]
    fn replacement_and_oversized_images_do_not_corrupt_accounting() {
        let cache = RasterCache::new(16);
        cache.insert(1, image(1));
        cache.insert(1, image(2));
        assert_eq!(cache.stats().bytes, 16);
        assert_eq!(cache.stats().entries, 1);
        cache.insert(2, RasterImage::solid(4, 4, Rgba::WHITE).unwrap());
        assert_eq!(cache.stats().rejected_oversized, 1);
        assert_eq!(cache.stats().bytes, 16);
        cache.clear();
        assert_eq!(cache.stats().entries, 0);
        assert_eq!(cache.stats().bytes, 0);
    }
}

use crate::image::Image;
use crate::image::ImageTag;
use lru::LruCache;
use std::cell::RefCell;
use std::num::NonZero;
use std::rc::Rc;

const CACHE_SIZE_MAX_ITEMS: usize = 128;
const CACHE_SIZE_MAX_MEMORY: usize = 256 * 1024 * 1024;

pub type SharedImage = Rc<RefCell<Image>>;

struct CachedImage {
    image: SharedImage,
    memory_usage: usize,
}

pub struct ImageCache {
    cache: LruCache<ImageTag, CachedImage>,
    memory_usage: usize,
}

impl ImageCache {
    pub fn new() -> Self {
        Self {
            cache: LruCache::new(NonZero::new(CACHE_SIZE_MAX_ITEMS).unwrap()),
            memory_usage: 0,
        }
    }

    pub fn put(&mut self, key: ImageTag, image: SharedImage) {
        let memory_usage = image.borrow().memory_usage();

        // Don't cache individual images larger than the budget.
        if memory_usage > CACHE_SIZE_MAX_MEMORY {
            return;
        }

        if let Some((_, evicted)) = self.cache.push(
            key,
            CachedImage {
                image: image.clone(),
                memory_usage,
            },
        ) {
            self.memory_usage = self
                .memory_usage
                .checked_sub(evicted.memory_usage)
                .expect("cache memory usage tracking desync");
        }

        self.memory_usage += memory_usage;

        while self.memory_usage > CACHE_SIZE_MAX_MEMORY {
            let (_, removed) = self
                .cache
                .pop_lru()
                .expect("cache memory usage tracking desync");
            self.memory_usage -= removed.memory_usage;
        }
    }

    pub fn get(&mut self, key: &ImageTag) -> Option<SharedImage> {
        self.cache.get(key).map(|item| item.image.clone())
    }

    pub fn contains(&self, key: &ImageTag) -> bool {
        self.cache.contains(key)
    }
}

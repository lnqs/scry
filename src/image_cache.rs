use crate::image::{Image, ImageQuality};
use lru::LruCache;
use std::cell::RefCell;
use std::error::Error;
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

const CACHE_SIZE_MAX_ITEMS: usize = 32;
const CACHE_SIZE_MAX_MEMORY: usize = 512 * 1024 * 1024;

pub type SharedImage = Rc<RefCell<Image>>;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct CacheKey {
    path: PathBuf,
    mtime: SystemTime,
    size: u64,
    quality: ImageQuality,
}

struct CachedImage {
    image: SharedImage,
    memory_usage: usize,
}

impl CacheKey {
    pub fn from_path(path: &Path, quality: ImageQuality) -> Result<Self, Box<dyn Error>> {
        let metadata = path.metadata()?;

        Ok(Self {
            path: path.to_path_buf(),
            mtime: metadata.modified()?,
            size: metadata.len(),
            quality,
        })
    }
}

pub struct ImageCache {
    cache: LruCache<CacheKey, CachedImage>,
    memory_usage: usize,
}

impl ImageCache {
    pub fn new() -> Self {
        Self {
            cache: LruCache::new(NonZero::new(CACHE_SIZE_MAX_ITEMS).unwrap()),
            memory_usage: 0,
        }
    }

    pub fn put(&mut self, key: CacheKey, image: SharedImage) {
        let memory_usage = image.borrow().memory_usage();

        // Don't cache individual images larger than the budget.
        if memory_usage > CACHE_SIZE_MAX_MEMORY {
            return;
        }

        let evicted = self.cache.put(
            key,
            CachedImage {
                image: image.clone(),
                memory_usage,
            },
        );

        if let Some(evicted) = evicted {
            self.memory_usage -= evicted.memory_usage;
        }

        self.memory_usage += memory_usage;

        while self.memory_usage > CACHE_SIZE_MAX_MEMORY {
            let (_, removed) = self.cache.pop_lru().expect("cache must not be empty");
            self.memory_usage -= removed.memory_usage;
        }
    }

    pub fn get(&mut self, key: &CacheKey) -> Option<SharedImage> {
        self.cache.get(key).map(|item| item.image.clone())
    }

    pub fn contains(&self, key: &CacheKey) -> bool {
        self.cache.contains(key)
    }
}

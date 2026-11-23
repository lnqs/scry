use crate::image::{DecodeMode, Image, ImageError};
use lru::LruCache;
use std::cell::RefCell;
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

const CACHE_SIZE_MAX_ITEMS: usize = 128;
const CACHE_SIZE_MAX_MEMORY: usize = 256 * 1024 * 1024;

pub type SharedImage = Rc<RefCell<Image>>;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct CacheKey {
    path: PathBuf,
    mtime: SystemTime,
    file_size: u64,
    decode_mode: DecodeMode,
}

struct CachedImage {
    image: SharedImage,
    memory_usage: usize,
}

impl CacheKey {
    pub fn from_path(path: &Path, decode_mode: &DecodeMode) -> Result<Self, ImageError> {
        let metadata = path.metadata()?;

        Ok(Self {
            path: path.to_path_buf(),
            mtime: metadata.modified()?,
            file_size: metadata.len(),
            decode_mode: decode_mode.clone(),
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

//! `LruCache`: the in-memory cache of merge results.
//!
//! Upstream: tales-from-a-dev/tailwind-merge-php src/Support/LruCache.php

use std::collections::HashMap;
use std::mem;

/// `LruCache`: two generations; the current one is replaced when it holds
/// more than `max_cache_size` entries.
#[derive(Debug, Clone, Default)]
pub struct LruCache {
    /// `$maxCacheSize`.
    pub max_cache_size: usize,
    cache_size: usize,
    cache: HashMap<String, String>,
    previous_cache: HashMap<String, String>,
}

impl LruCache {
    /// `new LruCache($maxCacheSize)`.
    pub fn new(max_cache_size: usize) -> Self {
        Self {
            max_cache_size,
            ..Self::default()
        }
    }

    /// `get($key)`.
    pub fn get(&mut self, key: &str) -> Option<String> {
        if let Some(value) = self.cache.get(key) {
            return Some(value.clone());
        }

        let value = self.previous_cache.get(key)?.clone();
        self.update(key, &value);
        Some(value)
    }

    /// `set($key, $value)`.
    pub fn set(&mut self, key: &str, value: &str) {
        if let Some(existing) = self.cache.get_mut(key) {
            value.clone_into(existing);
            return;
        }

        self.update(key, value);
    }

    fn update(&mut self, key: &str, value: &str) {
        self.cache.insert(key.to_owned(), value.to_owned());
        self.cache_size += 1;

        if self.cache_size > self.max_cache_size {
            self.cache_size = 0;
            self.previous_cache = mem::take(&mut self.cache);
        }
    }
}

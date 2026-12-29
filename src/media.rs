//! Size-bucketed cache for decoded, static Rune thumbnails. No polling or I/O.
use lru::LruCache;
use rune::Pixels;
use std::{
    hash::Hash,
    num::NonZeroUsize,
    time::{Duration, Instant},
};

/// Decode at the bucket edge in physical pixels, up to 1024 px.
pub fn thumbnail_bucket(px: u32) -> u32 {
    px.clamp(16, 1024).next_power_of_two()
}

/// Use cheap keys such as numeric IDs or `Arc<str>`. Include a revision for mutable assets.
/// The byte limit covers decoded RGBA data in this cache, separate from GPU residency.
/// Treat returned Pixels as read-only. External clones can outlive eviction.
pub struct ThumbnailCache<K = String> {
    images: LruCache<(K, u32), (Pixels, usize)>,
    misses: LruCache<(K, u32), Instant>,
    budget: usize,
    used: usize,
}

impl<K: Hash + Eq> ThumbnailCache<K> {
    pub fn new(max_bytes: usize) -> Self {
        Self {
            images: LruCache::new(NonZeroUsize::new(1024).unwrap()),
            misses: LruCache::new(NonZeroUsize::new(256).unwrap()),
            budget: max_bytes,
            used: 0,
        }
    }

    pub fn bytes_used(&self) -> usize {
        self.used
    }
    pub fn len(&self) -> usize {
        self.images.len()
    }
    pub fn is_empty(&self) -> bool {
        self.images.is_empty()
    }

    pub fn get(&mut self, key: K, px: u32) -> Option<&Pixels> {
        self.images
            .get(&(key, thumbnail_bucket(px)))
            .map(|(pixels, _)| pixels)
    }

    /// Reject images without accessible RGBA bytes or over budget without evicting a usable entry.
    pub fn insert(&mut self, key: K, px: u32, pixels: Pixels) -> bool {
        let Some(bytes) = pixels.with_rgba(|_, _, rgba| rgba.len()) else {
            return false;
        };
        if bytes == 0 || bytes > self.budget {
            return false;
        }
        let id = (key, thumbnail_bucket(px));
        self.misses.pop(&id);
        if let Some((_, old)) = self.images.pop(&id) {
            self.used -= old;
        }
        self.trim_to(self.budget - bytes);
        if let Some((_, (_, evicted))) = self.images.push(id, (pixels, bytes)) {
            self.used -= evicted;
        }
        self.used += bytes;
        true
    }

    /// Record a failed fetch with a lazy retry deadline. The miss list has its own entry limit.
    pub fn mark_missing(&mut self, key: K, px: u32, ttl: Duration) {
        let id = (key, thumbnail_bucket(px));
        if let Some((_, old)) = self.images.pop(&id) {
            self.used -= old;
        }
        if let Some(deadline) = Instant::now().checked_add(ttl) {
            self.misses.put(id, deadline);
        } else {
            self.misses.pop(&id);
        }
    }

    pub fn is_missing(&mut self, key: K, px: u32) -> bool {
        let id = (key, thumbnail_bucket(px));
        let Some(deadline) = self.misses.get(&id) else {
            return false;
        };
        if Instant::now() < *deadline {
            return true;
        }
        self.misses.pop(&id);
        false
    }

    fn trim_to(&mut self, limit: usize) {
        while self.used > limit {
            let Some((_, (_, bytes))) = self.images.pop_lru() else {
                break;
            };
            self.used -= bytes;
        }
    }

    /// Keep the most recently viewed quarter-budget and forget negative entries.
    pub fn trim_for_rest(&mut self) {
        self.misses.clear();
        self.trim_to(self.budget / 4);
    }

    pub fn clear(&mut self) {
        self.images.clear();
        self.misses.clear();
        self.used = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn image(w: u32) -> Pixels {
        Pixels::from_rgba(w, 1, vec![255; w as usize * 4])
    }

    #[test]
    fn hits_promote_and_eviction_counts_replacements() {
        let mut c = ThumbnailCache::new(16);
        for key in 0..4 {
            assert!(c.insert(key, 19, image(1)));
        }
        assert!(c.get(0, 32).is_some());
        assert!(c.get(0, 33).is_none());
        assert!(c.insert(4, 32, image(1)));
        assert!(c.get(1, 32).is_none());
        assert!(c.get(0, 32).is_some());
        assert!(c.insert(0, 32, image(2)));
        assert_eq!((c.len(), c.bytes_used()), (3, 16));
        assert!(!c.insert(0, 32, image(5)));
        assert_eq!(c.get(0, 32).unwrap().size(), (2, 1));
        assert_eq!(thumbnail_bucket(u32::MAX), 1024);
    }

    #[test]
    fn trim_keeps_hot_image_and_clears_negative_cache() {
        let mut c = ThumbnailCache::new(16);
        for key in 0..4 {
            c.insert(key, 64, image(1));
        }
        c.get(1, 64);
        c.mark_missing(5, 64, Duration::from_secs(60));
        assert!(c.is_missing(5, 60));
        assert!(!c.is_missing(5, 32));
        c.trim_for_rest();
        assert_eq!((c.len(), c.bytes_used()), (1, 4));
        assert!(c.get(1, 64).is_some());
        assert!(!c.is_missing(5, 60));
        c.mark_missing(1, 64, Duration::ZERO);
        assert!(!c.is_missing(1, 64));
        assert_eq!(c.bytes_used(), 0);
        c.mark_missing(1, 64, Duration::from_secs(30));
        assert!(c.insert(1, 64, image(1)));
        assert!(!c.is_missing(1, 64));
    }
}

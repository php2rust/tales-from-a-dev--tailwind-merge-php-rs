//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/LruCacheTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::support::lru_cache::LruCache;
use rstest::rstest;

#[test]
fn testItReturnsNullOnMiss() {
    let mut cache = LruCache::new(10);

    assert_eq!(None, cache.get("absent"));
}

#[test]
fn testItStoresAndReturnsValues() {
    let mut cache = LruCache::new(10);
    cache.set("key", "p-4");

    assert_eq!(Some("p-4".to_owned()), cache.get("key"));
}

/// Both are valid merge results: `merge('')` returns '' and `merge('0')`
/// returns '0'. A truthiness check would report them as permanent misses.
#[rstest]
#[case::empty_string("")]
#[case::zero_string("0")]
fn testItServesFalsyValuesFromTheCache(#[case] value: &str) {
    let mut cache = LruCache::new(10);
    cache.set("key", value);

    assert_eq!(Some(value.to_owned()), cache.get("key"));
}

#[test]
fn testItOverwritesAnExistingKeyWithoutGrowing() {
    let mut cache = LruCache::new(1);
    cache.set("key", "p-4");
    cache.set("key", "p-8");

    assert_eq!(Some("p-8".to_owned()), cache.get("key"));
}

#[test]
fn testItKeepsThePreviousGenerationReachable() {
    // Exceeding the size rotates the current generation into the previous
    // one, so earlier entries stay reachable for one more cycle.
    let mut cache = LruCache::new(1);
    cache.set("a", "p-4");
    cache.set("b", "p-8");

    assert_eq!(Some("p-4".to_owned()), cache.get("a"));
    assert_eq!(Some("p-8".to_owned()), cache.get("b"));
}

#[test]
fn testItEventuallyDropsTheOldestEntries() {
    let mut cache = LruCache::new(1);
    cache.set("a", "p-4");
    cache.set("b", "p-8");
    cache.set("c", "p-12");
    cache.set("d", "p-16");

    assert_eq!(None, cache.get("a"));
    assert_eq!(Some("p-16".to_owned()), cache.get("d"));
}

//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/CacheTest.php
//!
//! PHPUnit's `createMock(CacheInterface::class)` is a recording pool here:
//! it counts calls, records their arguments and answers `get()` from a
//! queue of return values or, for `createPool()`, from a real store.

#![expect(
    clippy::disallowed_types,
    reason = "TailwindMerge takes the PSR-16 pool as an Arc; the test keeps a handle to inspect it"
)]

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_tales_from_a_dev_tailwind_merge_php::TailwindMerge;
use psr_simple_cache::{CacheInterface, Throwable, Ttl};
use serde_json::json;
use twox_hash::XxHash3_64;

use crate::support::{ResetConfig, config};

#[derive(Debug, Default)]
struct Calls {
    get: Vec<String>,
    set: Vec<(String, Value)>,
    has: usize,
    get_returns: VecDeque<Value>,
    store: Option<HashMap<String, Value>>,
}

#[derive(Debug, Default)]
struct MockCache(Mutex<Calls>);

impl MockCache {
    fn returning(values: &[Value]) -> Arc<Self> {
        let cache = Self::default();
        cache.calls().get_returns = values.iter().cloned().collect();
        Arc::new(cache)
    }

    /// `createPool()`: a pool that really stores what it is given.
    fn pool() -> Arc<Self> {
        let cache = Self::default();
        cache.calls().store = Some(HashMap::new());
        Arc::new(cache)
    }

    fn calls(&self) -> MutexGuard<'_, Calls> {
        self.0.lock().unwrap()
    }
}

fn key(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

impl CacheInterface for MockCache {
    fn get(&self, key_bytes: &[u8], default: Value) -> Result<Value, Throwable> {
        let mut calls = self.calls();
        calls.get.push(key(key_bytes));
        if let Some(store) = &calls.store {
            return Ok(store.get(&key(key_bytes)).cloned().unwrap_or(default));
        }
        // A mock without a configured return value returns null.
        Ok(calls.get_returns.pop_front().unwrap_or(Value::Null))
    }

    fn set(&self, key_bytes: &[u8], value: Value, _ttl: Option<Ttl>) -> Result<bool, Throwable> {
        let mut calls = self.calls();
        calls.set.push((key(key_bytes), value.clone()));
        if let Some(store) = &mut calls.store {
            store.insert(key(key_bytes), value);
        }
        drop(calls);
        Ok(true)
    }

    fn delete(&self, _key: &[u8]) -> Result<bool, Throwable> {
        Ok(true)
    }

    fn clear(&self) -> bool {
        true
    }

    fn get_multiple(
        &self,
        _keys: &[&[u8]],
        _default: Value,
    ) -> Result<Vec<(Vec<u8>, Value)>, Throwable> {
        Ok(Vec::new())
    }

    fn set_multiple(
        &self,
        _values: &[(&[u8], Value)],
        _ttl: Option<Ttl>,
    ) -> Result<bool, Throwable> {
        Ok(true)
    }

    fn delete_multiple(&self, _keys: &[&[u8]]) -> Result<bool, Throwable> {
        Ok(true)
    }

    fn has(&self, key_bytes: &[u8]) -> Result<bool, Throwable> {
        let mut calls = self.calls();
        calls.has += 1;
        Ok(calls
            .store
            .as_ref()
            .is_some_and(|store| store.contains_key(&key(key_bytes))))
    }
}

fn as_pool(cache: &Arc<MockCache>) -> Arc<dyn CacheInterface> {
    Arc::clone(cache) as Arc<dyn CacheInterface>
}

fn string(value: &Value) -> String {
    match value {
        Value::String(string) => string.to_string_lossy().into_owned(),
        other => panic!("not a string: {other:?}"),
    }
}

#[test]
fn testItCachesResult() {
    let _tear_down = ResetConfig;
    let input = "text-red-500 text-green-500";
    let output = "text-green-500";

    // Keys are scoped by a fingerprint of the additional configuration so
    // that instances sharing a pool cannot collide; 'default' is the
    // fingerprint of an empty configuration.
    let cache_key = format!(
        "{:016x}",
        XxHash3_64::oneshot(format!("tailwind-merge-default-{input}").as_bytes())
    );

    let cache = MockCache::returning(&[Value::Null]);

    let tailwind_merge = TailwindMerge::new(PhpArray::new(), Some(as_pool(&cache)));

    assert_eq!(output, tailwind_merge.merge_strs(&[input]).unwrap());
    assert_eq!(output, tailwind_merge.merge_strs(&[input]).unwrap());

    // A single get() per pool lookup, not has() + get(). Only one lookup
    // happens here: the in-memory cache serves the second merge.
    let calls = cache.calls();
    assert_eq!(vec![cache_key.clone()], calls.get);
    assert_eq!(1, calls.set.len());
    assert_eq!(cache_key, calls.set[0].0);
    assert_eq!(output, string(&calls.set[0].1));
    assert_eq!(0, calls.has);
}

#[test]
fn testTheInMemoryCacheFrontsTheInjectedOne() {
    let _tear_down = ResetConfig;
    let cache = MockCache::returning(&[Value::Null]);

    let tailwind_merge =
        TailwindMerge::new(config(&json!({"cacheSize": 10})), Some(as_pool(&cache)));

    let first = tailwind_merge
        .merge_strs(&["text-red-500 text-green-500"])
        .unwrap();
    let second = tailwind_merge
        .merge_strs(&["text-red-500 text-green-500"])
        .unwrap();

    assert_eq!("text-green-500", first);
    assert_eq!(first, second);

    // Both caches miss once, then the result is written to both. The second
    // merge is served from memory, so the PSR-16 cache is never consulted
    // again.
    let calls = cache.calls();
    assert_eq!(1, calls.get.len());
    assert_eq!(1, calls.set.len());
}

#[test]
fn testItPromotesAnInjectedCacheHitIntoMemory() {
    let _tear_down = ResetConfig;
    let cache = MockCache::returning(&[Value::from("text-green-500")]);

    let tailwind_merge =
        TailwindMerge::new(config(&json!({"cacheSize": 10})), Some(as_pool(&cache)));

    let first = tailwind_merge
        .merge_strs(&["text-red-500 text-green-500"])
        .unwrap();
    let second = tailwind_merge
        .merge_strs(&["text-red-500 text-green-500"])
        .unwrap();

    assert_eq!("text-green-500", first);
    assert_eq!(first, second);

    // The value is already in the PSR-16 cache, so it is read once and
    // promoted; the second merge must not go back to it.
    let calls = cache.calls();
    assert_eq!(1, calls.get.len());
    assert_eq!(0, calls.set.len());
}

#[test]
fn testItUsesTheInjectedCacheAloneWhenTheInMemoryOneIsDisabled() {
    let _tear_down = ResetConfig;
    let output = "text-green-500";

    // `cacheSize` disabled, so nothing fronts the PSR-16 cache and every
    // merge pays a round trip.
    let cache = MockCache::returning(&[Value::Null, Value::from(output)]);

    let tailwind_merge =
        TailwindMerge::new(config(&json!({"cacheSize": 0})), Some(as_pool(&cache)));

    assert_eq!(
        output,
        tailwind_merge
            .merge_strs(&["text-red-500 text-green-500"])
            .unwrap()
    );
    assert_eq!(
        output,
        tailwind_merge
            .merge_strs(&["text-red-500 text-green-500"])
            .unwrap()
    );

    let calls = cache.calls();
    assert_eq!(2, calls.get.len());
    assert_eq!(1, calls.set.len());
    assert_eq!(0, calls.has);
}

#[test]
fn testItDoesNotTouchAnInjectedCacheWhenNoneIsGiven() {
    let _tear_down = ResetConfig;
    let cache = MockCache::returning(&[]);

    let tailwind_merge = TailwindMerge::new(config(&json!({"cacheSize": 10})), None);

    assert_eq!(
        "text-green-500",
        tailwind_merge
            .merge_strs(&["text-red-500 text-green-500"])
            .unwrap()
    );
    assert_eq!(
        "text-green-500",
        tailwind_merge
            .merge_strs(&["text-red-500 text-green-500"])
            .unwrap()
    );

    let calls = cache.calls();
    assert_eq!(0, calls.has);
    assert_eq!(0, calls.get.len());
    assert_eq!(0, calls.set.len());
    drop(calls);
}

#[test]
fn testItStillMergesWhenCachingIsDisabled() {
    let _tear_down = ResetConfig;
    let tailwind_merge = TailwindMerge::new(config(&json!({"cacheSize": 0})), None);

    assert_eq!(
        "text-green-500",
        tailwind_merge
            .merge_strs(&["text-red-500 text-green-500"])
            .unwrap()
    );
    assert_eq!(
        "text-green-500",
        tailwind_merge
            .merge_strs(&["text-red-500 text-green-500"])
            .unwrap()
    );
}

#[test]
fn testDifferentConfigurationsDoNotShareCacheEntries() {
    let _tear_down = ResetConfig;
    let pool = MockCache::pool();

    let plain = TailwindMerge::new(PhpArray::new(), Some(as_pool(&pool)));
    let prefixed = TailwindMerge::new(config(&json!({"prefix": "tw"})), Some(as_pool(&pool)));

    // Without the `tw` prefix these are external classes and must survive,
    // so the two instances disagree on the same input by design.
    assert_eq!("p-4", plain.merge_strs(&["p-2 p-4"]).unwrap());
    assert_eq!("p-2 p-4", prefixed.merge_strs(&["p-2 p-4"]).unwrap());
}

#[test]
fn testEquivalentConfigurationsShareCacheEntries() {
    let _tear_down = ResetConfig;
    let pool = MockCache::pool();

    TailwindMerge::new(config(&json!({"prefix": "tw"})), Some(as_pool(&pool)))
        .merge_strs(&["tw:p-2 tw:p-4"])
        .unwrap();
    let entries_after_first = pool.calls().store.as_ref().unwrap().len();

    TailwindMerge::new(config(&json!({"prefix": "tw"})), Some(as_pool(&pool)))
        .merge_strs(&["tw:p-2 tw:p-4"])
        .unwrap();

    assert_eq!(
        entries_after_first,
        pool.calls().store.as_ref().unwrap().len(),
        "An equivalent configuration must not fragment the cache."
    );
}

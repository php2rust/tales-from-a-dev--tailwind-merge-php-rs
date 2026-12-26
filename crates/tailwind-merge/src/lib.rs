//! Port of tales-from-a-dev/tailwind-merge-php: merges Tailwind CSS class
//! lists without style conflicts.
//!
//! Upstream: tales-from-a-dev/tailwind-merge-php src/TailwindMerge.php src/TailwindMergeInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "the default merger is shared by every instance, as upstream's static property; the PSR-16 pool is shared with its owner"
)]

pub mod support;
pub mod validators;
pub mod value_objects;

use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::{error, fmt};

use php2rs_compatibility_tools::value::object::Closure;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value, numeric, ops};
use psr_simple_cache::{CacheInterface, Throwable};
use twox_hash::XxHash3_64;

use crate::support::class_list_merger::ClassListMerger;
use crate::support::config::Config;
use crate::support::lru_cache::LruCache;
use crate::validators::ValidatorClosure;

/// `TalesFromADev\TailwindMerge\TailwindMerge`.
pub const TAILWIND_MERGE: &str = "TalesFromADev\\TailwindMerge\\TailwindMerge";
/// `TalesFromADev\TailwindMerge\TailwindMergeInterface`.
pub const TAILWIND_MERGE_INTERFACE: &str = "TalesFromADev\\TailwindMerge\\TailwindMergeInterface";

/// An exception `merge()` throws.
#[derive(Debug, Clone)]
pub enum Error {
    /// `\TypeError`: a class list that is not a string or an array of
    /// strings.
    Type(String),
    /// An exception of the injected PSR-16 pool.
    Cache(Throwable),
    /// What a validator closure of the configuration throws.
    Validator(Thrown),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Type(message) => f.write_str(message),
            Self::Cache(error) => fmt::Display::fmt(error, f),
            Self::Validator(thrown) => fmt::Display::fmt(thrown, f),
        }
    }
}

impl error::Error for Error {}

/// `TailwindMergeInterface`.
pub trait TailwindMergeInterface: Send + Sync {
    /// `merge(...$args)`: each argument is a string or an array of them,
    /// nested to any depth.
    fn merge(&self, args: &[Value]) -> Result<String, Error>;
}

/// `TailwindMerge`.
pub struct TailwindMerge {
    merger: Arc<Mutex<ClassListMerger>>,
    lru_cache: Option<Mutex<LruCache>>,
    /// Embeds a configuration fingerprint so instances sharing a cache
    /// pool cannot read each other's results.
    cache_key_prefix: String,
    cache: Option<Arc<dyn CacheInterface>>,
}

impl fmt::Debug for TailwindMerge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TailwindMerge")
            .field("cache_key_prefix", &self.cache_key_prefix)
            .field("cache", &self.cache.is_some())
            .finish_non_exhaustive()
    }
}

impl Default for TailwindMerge {
    fn default() -> Self {
        Self::new(PhpArray::new(), None)
    }
}

/// A lock that a panic in another holder does not poison for good: the
/// merger and cache state stay valid after any partial update.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    if let Ok(guard) = mutex.lock() {
        return guard;
    }
    // The state the panicking holder left is still a valid memo.
    mutex.clear_poison();
    relock(mutex)
}

#[expect(
    clippy::panic,
    reason = "a lock poisoned again right after clearing it"
)]
fn relock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|_| panic!("tailwind-merge lock poisoned"))
}

impl TailwindMerge {
    /// `new TailwindMerge($additionalConfiguration, $cache)`.
    pub fn new(additional_configuration: PhpArray, cache: Option<Arc<dyn CacheInterface>>) -> Self {
        static DEFAULT_MERGER: OnceLock<Arc<Mutex<ClassListMerger>>> = OnceLock::new();

        let fingerprint = fingerprint(&additional_configuration);
        let is_empty = additional_configuration.is_empty();

        // The class map depends on nothing else, so other options keep the
        // precompiled one.
        let use_default_class_map = additional_configuration.get(&Key::from("theme")).is_none()
            && additional_configuration
                .get(&Key::from("classGroups"))
                .is_none();

        Config::set_additional_config(additional_configuration);

        let configuration = Config::get_merged_config();

        let merger =
            if is_empty {
                Arc::clone(DEFAULT_MERGER.get_or_init(|| {
                    Arc::new(Mutex::new(ClassListMerger::new(&configuration, true)))
                }))
            } else {
                Arc::new(Mutex::new(ClassListMerger::new(
                    &configuration,
                    use_default_class_map,
                )))
            };

        // Fronts an injected PSR-16 pool: a round trip per merge is too
        // costly (see #15).
        let cache_size = configuration
            .get(&Key::from("cacheSize"))
            .cloned()
            .unwrap_or_default();
        let lru_cache = (ops::compare(&cache_size, &Value::Int(0)).is_gt()).then(|| {
            Mutex::new(LruCache::new(
                usize::try_from(ops::to_int(&cache_size)).unwrap_or(0),
            ))
        });

        Self {
            merger,
            lru_cache,
            cache_key_prefix: format!("tailwind-merge-{fingerprint}-"),
            cache,
        }
    }

    /// `merge(...)` of plain strings.
    pub fn merge_strs(&self, class_lists: &[&str]) -> Result<String, Error> {
        let args: Vec<Value> = class_lists.iter().map(|&list| Value::from(list)).collect();
        TailwindMergeInterface::merge(self, &args)
    }

    fn get_cached(&self, key: &str) -> Result<Option<String>, Error> {
        if let Some(lru_cache) = &self.lru_cache
            && let Some(cached_value) = lock(lru_cache).get(key)
        {
            return Ok(Some(cached_value));
        }

        // Not has() then get(): that doubles the round trips.
        let Some(cache) = &self.cache else {
            return Ok(None);
        };
        let Value::String(cached_value) = cache
            .get(key.as_bytes(), Value::Null)
            .map_err(Error::Cache)?
        else {
            return Ok(None);
        };
        let cached_value = cached_value.to_string_lossy().into_owned();

        if let Some(lru_cache) = &self.lru_cache {
            lock(lru_cache).set(key, &cached_value);
        }

        Ok(Some(cached_value))
    }

    fn set_cached(&self, key: &str, value: &str) -> Result<(), Error> {
        if let Some(lru_cache) = &self.lru_cache {
            lock(lru_cache).set(key, value);
        }
        if let Some(cache) = &self.cache {
            cache
                .set(key.as_bytes(), Value::from(value), None)
                .map_err(Error::Cache)?;
        }
        Ok(())
    }
}

impl TailwindMergeInterface for TailwindMerge {
    fn merge(&self, args: &[Value]) -> Result<String, Error> {
        let mut flattened = Vec::new();
        flatten(args.iter(), &mut flattened)?;
        let class_list = flattened.join(" ");

        if self.cache.is_none() && self.lru_cache.is_none() {
            return lock(&self.merger)
                .merge(&class_list)
                .map_err(Error::Validator);
        }

        let key = xxh3(&format!("{}{class_list}", self.cache_key_prefix));

        if let Some(cached_value) = self.get_cached(&key)? {
            return Ok(cached_value);
        }

        let merged_classes = lock(&self.merger)
            .merge(&class_list)
            .map_err(Error::Validator)?;

        self.set_cached(&key, &merged_classes)?;

        Ok(merged_classes)
    }
}

/// `hash('xxh3', $data)`.
fn xxh3(data: &str) -> String {
    format!("{:016x}", XxHash3_64::oneshot(data.as_bytes()))
}

/// `flatten($classLists)`.
fn flatten<'a>(
    class_lists: impl Iterator<Item = &'a Value>,
    flattened: &mut Vec<String>,
) -> Result<(), Error> {
    for class_list in class_lists {
        match class_list {
            Value::Array(array) => flatten(array.values(), flattened)?,
            Value::Resource(_) => return Err(type_error(class_list)),
            _ => match class_list.to_php_string_or_stringable() {
                Some(string) => flattened.push(string.to_string_lossy().into_owned()),
                None => return Err(type_error(class_list)),
            },
        }
    }
    Ok(())
}

fn type_error(value: &Value) -> Error {
    Error::Type(format!(
        "Class lists must be strings or arrays of strings, {} given.",
        value.debug_type()
    ))
}

/// `fingerprint($configuration)`: stable across processes for a
/// persistent cache pool.
fn fingerprint(configuration: &PhpArray) -> String {
    if configuration.is_empty() {
        return "default".to_owned();
    }

    xxh3(&describe(&Value::Array(configuration.clone())))
}

/// `describe($value)`.
fn describe(value: &Value) -> String {
    match value {
        Value::Array(array) => {
            let parts: Vec<String> = array
                .iter()
                .map(|(key, item)| {
                    format!("{}:{}", support::class_map::key_string(key), describe(item))
                })
                .collect();
            format!("[{}]", parts.join(","))
        }
        Value::Object(object) => {
            if let Some(ValidatorClosure(validator)) = object.downcast_ref::<ValidatorClosure>() {
                // Upstream: the file and line of the closure's definition,
                // stable for a given release. This port names the
                // validator method, as stable.
                return format!("fn@{}::validate", validator.class());
            }
            if object.downcast_ref::<Closure>().is_some() {
                // A Rust closure has no definition site to name: its
                // address keeps distinct closures apart within the process.
                return format!("fn@{:p}", Arc::as_ptr(object).cast::<()>());
            }
            let properties: Vec<String> = object.properties().values().map(describe).collect();
            format!("{}({})", object.class(), properties.join(","))
        }
        Value::Null => "NULL".to_owned(),
        Value::Bool(value) => if *value { "true" } else { "false" }.to_owned(),
        Value::Int(value) => value.to_string(),
        Value::Float(value) => numeric::var_export_float(*value),
        Value::String(value) => var_export_string(&value.to_string_lossy()),
        Value::Resource(_) => "resource".to_owned(),
    }
}

/// `var_export($string, true)`.
fn var_export_string(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('\'', "\\'");
    format!("'{}'", escaped.replace('\0', "' . \"\\0\" . '"))
}

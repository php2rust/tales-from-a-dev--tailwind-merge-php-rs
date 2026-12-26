//! `Config`: the default configuration and the additional configuration
//! merged into it.
//!
//! Upstream: tales-from-a-dev/tailwind-merge-php src/Support/Config.php
//!
//! Upstream builds the default configuration in PHP code; this port reads
//! the same array from `data/default_config.json`, recorded from PHP
//! (`scripts/record.sh default-config`). Each call builds new validator
//! closures and `ThemeGetter` objects, as each PHP call does.
//!
//! The static properties of upstream's `Config` are per thread here, so
//! that tests that run in parallel threads do not share them.

use std::cell::RefCell;
use std::sync::OnceLock;

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::validators::Validator;
use crate::value_objects::ThemeGetter;

const DEFAULT_CONFIG: &str = include_str!("../../data/default_config.json");

/// The configuration array (`@phpstan-type Configuration`).
pub type Configuration = PhpArray;

#[derive(Default)]
struct State {
    /// `$additionalConfig`.
    additional: PhpArray,
    /// `$mergedConfig`.
    merged: Option<PhpArray>,
    /// `$lastAdditionalConfig`.
    last_additional: Option<PhpArray>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// `Config`.
#[derive(Debug, Default, Clone, Copy)]
pub struct Config;

impl Config {
    /// `Config::getMergedConfig()`.
    pub fn get_merged_config() -> Configuration {
        STATE.with(|state| {
            let mut state = state.borrow_mut();

            // Return the memo untouched: re-merging concatenates lists again.
            if let (Some(merged), Some(last)) = (&state.merged, &state.last_additional)
                && identical(last, &state.additional)
            {
                return merged.clone();
            }

            let mut config = Self::get_default_config();

            for (key, additional_config) in state.additional.iter() {
                if is_mergeable(additional_config) {
                    let merged = merge_property_recursively(&config, key, additional_config);
                    config.insert(key.clone(), merged);
                }
            }

            state.last_additional = Some(state.additional.clone());
            state.merged = Some(config.clone());

            config
        })
    }

    /// `Config::reset()`.
    pub fn reset() {
        STATE.with(|state| *state.borrow_mut() = State::default());
    }

    /// `Config::getDefaultConfig()`.
    ///
    /// # Panics
    ///
    /// When the recorded data file is not valid (a build defect, not input).
    #[expect(
        clippy::expect_used,
        reason = "the recorded data file is part of the crate; tests check it"
    )]
    pub fn get_default_config() -> Configuration {
        static JSON: OnceLock<serde_json::Value> = OnceLock::new();
        let json = JSON.get_or_init(|| {
            serde_json::from_str(DEFAULT_CONFIG).expect("data/default_config.json is valid")
        });
        match decode(json) {
            Some(Value::Array(config)) => config,
            _ => panic!("data/default_config.json is not a configuration array"),
        }
    }

    /// `Config::setAdditionalConfig($additionalConfig)`.
    pub fn set_additional_config(additional_config: PhpArray) {
        STATE.with(|state| state.borrow_mut().additional = additional_config);
    }

    /// `Config::fromTheme($key)`.
    pub fn from_theme(key: &str) -> Value {
        Value::new_object(ThemeGetter::new(key))
    }
}

/// `$a === $b` for two arrays.
fn identical(a: &PhpArray, b: &PhpArray) -> bool {
    Value::Array(a.clone()).identical(&Value::Array(b.clone()))
}

/// `\is_array($value) || \is_scalar($value) || null === $value`.
const fn is_mergeable(value: &Value) -> bool {
    matches!(
        value,
        Value::Null
            | Value::Bool(_)
            | Value::Int(_)
            | Value::Float(_)
            | Value::String(_)
            | Value::Array(_)
    )
}

/// `mergePropertyRecursively($baseConfig, $mergeKey, $mergeValue)`.
fn merge_property_recursively(
    base_config: &PhpArray,
    merge_key: &Key,
    merge_value: &Value,
) -> Value {
    let Some(base_value) = base_config.get(merge_key) else {
        return merge_value.clone();
    };

    let merge_array = match merge_value {
        Value::Array(array) => array,
        Value::String(_) | Value::Int(_) | Value::Float(_) | Value::Bool(_) | Value::Null => {
            return merge_value.clone();
        }
        // Upstream only passes arrays and scalars here.
        _ => return merge_value.clone(),
    };

    if merge_array.is_list() {
        if let Value::Array(base_array) = base_value
            && base_array.is_list()
        {
            let mut concatenated = base_array.clone();
            for value in merge_array.values() {
                // A list never has a next key that is taken.
                let _ = concatenated.push(value.clone());
            }
            return Value::Array(concatenated);
        }

        return merge_value.clone();
    }

    let Value::Array(base_array) = base_value else {
        return merge_value.clone();
    };

    let mut base_array = base_array.clone();
    for (key, value) in merge_array.iter() {
        if is_mergeable(value) {
            // `(string) $key` as an array key is the same key again.
            let merged = merge_property_recursively(&base_array, key, value);
            base_array.insert(key.clone(), merged);
        }
    }

    Value::Array(base_array)
}

/// A value of the recorded JSON as the PHP value it stands for.
fn decode(json: &serde_json::Value) -> Option<Value> {
    Some(match json {
        serde_json::Value::Null => Value::Null,
        serde_json::Value::Bool(value) => Value::Bool(*value),
        serde_json::Value::Number(number) => match number.as_i64() {
            Some(int) => Value::Int(int),
            None => Value::Float(number.as_f64()?),
        },
        serde_json::Value::String(string) => Value::from(string.as_str()),
        serde_json::Value::Array(list) => {
            let mut array = PhpArray::new();
            for item in list {
                array.push(decode(item)?).ok()?;
            }
            Value::Array(array)
        }
        serde_json::Value::Object(object) => {
            if let Some(entries) = object.get("map") {
                let mut array = PhpArray::new();
                for entry in entries.as_array()? {
                    let value = decode(entry.get(1)?)?;
                    match entry.get(0)? {
                        serde_json::Value::Number(number) => array.insert(number.as_i64()?, value),
                        serde_json::Value::String(key) => array.insert(key.as_str(), value),
                        _ => return None,
                    }
                }
                Value::Array(array)
            } else if let Some(validator) = object.get("validator") {
                Validator::from_short_name(validator.as_str()?)?.callable()
            } else {
                Config::from_theme(object.get("theme")?.as_str()?)
            }
        }
    })
}

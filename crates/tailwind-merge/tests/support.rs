//! Helpers shared by the tests.
//!
//! Upstream: none

use std::fs;
use std::path::PathBuf;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_tales_from_a_dev_tailwind_merge_php::TailwindMerge;
use php2rs_tales_from_a_dev_tailwind_merge_php::support::class_map::key_string;
use php2rs_tales_from_a_dev_tailwind_merge_php::support::config::Config;

/// `(new TailwindMerge())->merge($input)`.
pub fn merge(input: &str) -> String {
    TailwindMerge::default().merge_strs(&[input]).unwrap()
}

/// A list of strings as a PHP array value.
pub fn list(items: &[&str]) -> Value {
    let mut array = PhpArray::new();
    for &item in items {
        array.push(Value::from(item)).unwrap();
    }
    Value::Array(array)
}

/// A PHP configuration array written as JSON: a JSON array is a list, an
/// object an array with keys in the order written, and `{"$theme": key}`
/// is `Config::fromTheme(key)`.
pub fn config(json: &serde_json::Value) -> PhpArray {
    match value(json) {
        Value::Array(array) => array,
        other => panic!("not an array: {other:?}"),
    }
}

fn value(json: &serde_json::Value) -> Value {
    match json {
        serde_json::Value::Null => Value::Null,
        serde_json::Value::Bool(value) => Value::Bool(*value),
        serde_json::Value::Number(number) => number
            .as_i64()
            .map_or_else(|| Value::Float(number.as_f64().unwrap()), Value::Int),
        serde_json::Value::String(string) => Value::from(string.as_str()),
        serde_json::Value::Array(items) => {
            let mut array = PhpArray::new();
            for item in items {
                array.push(value(item)).unwrap();
            }
            Value::Array(array)
        }
        serde_json::Value::Object(object) => {
            if let Some(key) = object.get("$theme") {
                return Config::from_theme(key.as_str().unwrap());
            }
            let mut array = PhpArray::new();
            for (key, item) in object {
                array.insert(key.as_str(), value(item));
            }
            Value::Array(array)
        }
    }
}

/// The path of a file under `tests/data`.
pub fn data_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join(name)
}

/// A JSON file under `tests/data`.
pub fn read_json(name: &str) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(data_path(name)).unwrap()).unwrap()
}

/// A PHP value as JSON: a list is an array, any other array an object.
pub fn to_json(value: &Value) -> serde_json::Value {
    match value {
        Value::Null => serde_json::Value::Null,
        Value::Bool(value) => serde_json::Value::Bool(*value),
        Value::Int(value) => serde_json::Value::from(*value),
        Value::Float(value) => serde_json::Value::from(*value),
        Value::String(value) => serde_json::Value::from(value.to_string_lossy().into_owned()),
        Value::Array(array) if array.is_list() => {
            serde_json::Value::Array(array.values().map(to_json).collect())
        }
        Value::Array(array) => serde_json::Value::Object(
            array
                .iter()
                .map(|(key, item)| (key_string(key), to_json(item)))
                .collect(),
        ),
        other => serde_json::Value::String(format!("{other:?}")),
    }
}

/// `tearDown(): Config::reset()`: resets the configuration when dropped.
pub struct ResetConfig;

impl Drop for ResetConfig {
    fn drop(&mut self) {
        Config::reset();
    }
}

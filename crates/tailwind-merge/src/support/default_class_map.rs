//! `DefaultClassMap`: the class map of the default configuration, as
//! upstream precompiles it.
//!
//! Upstream: tales-from-a-dev/tailwind-merge-php src/Support/DefaultClassMap.php
//!
//! Upstream generates `DefaultClassMap.php` from the default
//! configuration; this port reads the same constants from
//! `data/default_class_map.json`, recorded from PHP
//! (`scripts/record.sh default-class-map`).

use std::sync::OnceLock;

use super::class_map_compiler::CompiledClassMap;
use crate::validators::{Callable, Validator};

const DEFAULT_CLASS_MAP: &str = include_str!("../../data/default_class_map.json");

/// `['literals' => DefaultClassMap::LITERALS, 'validators' => DefaultClassMap::VALIDATORS]`.
///
/// # Panics
///
/// When the recorded data file is not valid (a build defect, not input).
#[expect(
    clippy::expect_used,
    reason = "the recorded data file is part of the crate; tests check it"
)]
pub fn default_class_map() -> &'static CompiledClassMap {
    static MAP: OnceLock<CompiledClassMap> = OnceLock::new();
    MAP.get_or_init(|| parse(DEFAULT_CLASS_MAP).expect("data/default_class_map.json is valid"))
}

fn parse(json: &str) -> Option<CompiledClassMap> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    let mut map = CompiledClassMap::default();
    for entry in value.get("literals")?.as_array()? {
        let path = entry.get(0)?.as_str()?;
        let class_group_id = entry.get(1)?.as_str()?;
        map.literals.insert(path, class_group_id.to_owned());
    }
    for entry in value.get("validators")?.as_array()? {
        let path = entry.get(0)?.as_str()?;
        let mut list = Vec::new();
        for validator in entry.get(1)?.as_array()? {
            let class = Validator::from_short_name(validator.get(0)?.as_str()?)?;
            let class_group_id = validator.get(1)?.as_str()?;
            list.push((Callable::Validator(class), class_group_id.to_owned()));
        }
        map.validators.insert(path, list);
    }
    Some(map)
}

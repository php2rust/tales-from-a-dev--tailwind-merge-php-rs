//! `ClassGroupUtils`: finds the class group of a class name and the
//! class groups it conflicts with.
//!
//! Upstream: tales-from-a-dev/tailwind-merge-php src/Support/ClassGroupUtils.php

use std::collections::HashMap;
use std::mem;

use php_value::{PhpArray, Thrown, Value};

use super::class_map::{CLASS_PART_SEPARATOR, key_string};
use super::class_map_compiler::{ClassMapCompiler, CompiledClassMap};
use super::default_class_map::default_class_map;

// Two dots, because plugins use one as their class group prefix.
const ARBITRARY_PROPERTY_PREFIX: &str = "arbitrary..";

/// Bounds the memo for long-running workers merging generated class names.
const CLASS_GROUP_ID_CACHE_LIMIT: usize = 5000;

/// The compiled class map: the precompiled default one or one compiled on
/// first use.
#[derive(Debug, Clone)]
enum CompiledMap {
    Default,
    Lazy(Option<CompiledClassMap>),
}

/// `ClassGroupUtils`.
#[derive(Debug, Clone)]
pub struct ClassGroupUtils {
    theme: PhpArray,
    class_groups: PhpArray,
    conflicting_class_groups: HashMap<String, Vec<String>>,
    conflicting_class_group_modifiers: HashMap<String, Vec<String>>,
    compiled_class_map: CompiledMap,
    class_group_id_cache: HashMap<String, Option<String>>,
    previous_class_group_id_cache: HashMap<String, Option<String>>,
    misses_since_full: usize,
}

/// `array<string, array<int, string>>` of a configuration value.
pub fn string_lists(value: Option<&Value>) -> HashMap<String, Vec<String>> {
    let mut lists = HashMap::new();
    if let Some(Value::Array(array)) = value {
        for (key, list) in array.iter() {
            lists.insert(key_string(key), string_list(Some(list)));
        }
    }
    lists
}

/// `list<string>` of a configuration value.
pub fn string_list(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Array(list)) => list
            .values()
            .filter_map(|value| match value {
                Value::String(string) => Some(string.to_string_lossy().into_owned()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

impl ClassGroupUtils {
    /// `new ClassGroupUtils($theme, $classGroups, $conflictingClassGroups,
    /// $conflictingClassGroupModifiers, $useDefaultClassMap)`.
    ///
    /// `use_default_class_map` only when `theme` and `classGroups` are the
    /// defaults.
    pub fn new(
        theme: PhpArray,
        class_groups: PhpArray,
        conflicting_class_groups: HashMap<String, Vec<String>>,
        conflicting_class_group_modifiers: HashMap<String, Vec<String>>,
        use_default_class_map: bool,
    ) -> Self {
        Self {
            theme,
            class_groups,
            conflicting_class_groups,
            conflicting_class_group_modifiers,
            compiled_class_map: if use_default_class_map {
                CompiledMap::Default
            } else {
                CompiledMap::Lazy(None)
            },
            class_group_id_cache: HashMap::new(),
            previous_class_group_id_cache: HashMap::new(),
            misses_since_full: 0,
        }
    }

    /// `getClassGroupId($class)`: errs with what a validator closure
    /// throws, and caches nothing then.
    pub fn get_class_group_id(&mut self, class: &str) -> Result<Option<String>, Thrown> {
        if let Some(class_group_id) = self.class_group_id_cache.get(class) {
            return Ok(class_group_id.clone());
        }

        let class_group_id = match self.previous_class_group_id_cache.get(class) {
            Some(class_group_id) => class_group_id.clone(),
            None => self.resolve_class_group_id(class)?,
        };

        if self.class_group_id_cache.len() < CLASS_GROUP_ID_CACHE_LIMIT {
            self.class_group_id_cache
                .insert(class.to_owned(), class_group_id.clone());
        } else {
            self.misses_since_full += 1;
            if self.misses_since_full >= CLASS_GROUP_ID_CACHE_LIMIT {
                self.previous_class_group_id_cache = mem::replace(
                    &mut self.class_group_id_cache,
                    HashMap::from([(class.to_owned(), class_group_id.clone())]),
                );
                self.misses_since_full = 0;
            }
        }

        Ok(class_group_id)
    }

    fn compiled_class_map(&mut self) -> &CompiledClassMap {
        match &mut self.compiled_class_map {
            CompiledMap::Default => default_class_map(),
            CompiledMap::Lazy(compiled) => compiled
                .get_or_insert_with(|| ClassMapCompiler::compile(&self.class_groups, &self.theme)),
        }
    }

    fn resolve_class_group_id(&mut self, class: &str) -> Result<Option<String>, Thrown> {
        if class.starts_with('[') && class.ends_with(']') {
            return Ok(get_group_id_for_arbitrary_property(class));
        }

        // Negative values like `-inset-1` start with an empty part.
        let class = class.strip_prefix(CLASS_PART_SEPARATOR).unwrap_or(class);

        let compiled_class_map = self.compiled_class_map();

        if let Some(class_group_id) = compiled_class_map.literals.get(class) {
            return Ok(Some(class_group_id.clone()));
        }

        // Validators of the deepest matching trie node first, as upstream's walk.
        let separator_positions: Vec<usize> = class
            .match_indices(CLASS_PART_SEPARATOR)
            .map(|(position, _)| position)
            .collect();

        let rest_starts = separator_positions
            .iter()
            .rev()
            .map(|position| position + 1)
            .chain([0]);
        for rest_start in rest_starts {
            let Some(validators) = compiled_class_map.validators.get(&class[..rest_start]) else {
                continue;
            };

            let class_rest = &class[rest_start..];

            for (validator, class_group_id) in validators {
                if validator.call(class_rest)? {
                    return Ok(Some(class_group_id.clone()));
                }
            }
        }

        Ok(None)
    }

    /// `getConflictingClassGroupIds($classGroupId, $hasPostfixModifier)`.
    pub fn get_conflicting_class_group_ids(
        &self,
        class_group_id: &str,
        has_postfix_modifier: bool,
    ) -> Vec<String> {
        let modifier_conflicts = self
            .conflicting_class_group_modifiers
            .get(class_group_id)
            .map_or(&[][..], Vec::as_slice);
        let base_conflicts = self
            .conflicting_class_groups
            .get(class_group_id)
            .map_or(&[][..], Vec::as_slice);

        if has_postfix_modifier && !modifier_conflicts.is_empty() {
            return [base_conflicts, modifier_conflicts].concat();
        }

        base_conflicts.to_vec()
    }
}

fn get_group_id_for_arbitrary_property(class_name: &str) -> Option<String> {
    let content = class_name.get(1..class_name.len() - 1)?;
    let colon_index = content.find(':')?;

    let property = &content[..colon_index];

    if !property.is_empty() && property != "0" {
        return Some(format!("{ARBITRARY_PROPERTY_PREFIX}{property}"));
    }

    None
}

//! `ClassMapCompiler`: flattens the class map trie into literal paths and
//! validator prefixes.
//!
//! Upstream: tales-from-a-dev/tailwind-merge-php src/Support/ClassMapCompiler.php

use std::collections::HashMap;

use php2rs_compatibility_tools::value::PhpArray;

use super::class_map::{CLASS_PART_SEPARATOR, ClassMap};
use crate::validators::Callable;
use crate::value_objects::ClassPartObject;

/// A map that keeps insertion order, as PHP arrays do.
#[derive(Debug, Clone)]
pub struct OrderedMap<V> {
    entries: Vec<(String, V)>,
    index: HashMap<String, usize>,
}

impl<V> Default for OrderedMap<V> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            index: HashMap::new(),
        }
    }
}

impl<V> OrderedMap<V> {
    /// `$map[$key] ?? null`.
    pub fn get(&self, key: &str) -> Option<&V> {
        self.index.get(key).map(|&i| &self.entries[i].1)
    }

    /// `$map[$key] = $value`.
    pub fn insert(&mut self, key: &str, value: V) {
        if let Some(&i) = self.index.get(key) {
            self.entries[i].1 = value;
        } else {
            self.index.insert(key.to_owned(), self.entries.len());
            self.entries.push((key.to_owned(), value));
        }
    }

    /// `$map[$key] ??= ...` then the entry.
    pub fn entry_or_insert_with(&mut self, key: &str, value: impl FnOnce() -> V) -> &mut V {
        let i = if let Some(&i) = self.index.get(key) {
            i
        } else {
            self.index.insert(key.to_owned(), self.entries.len());
            self.entries.push((key.to_owned(), value()));
            self.entries.len() - 1
        };
        &mut self.entries[i].1
    }

    /// The entries, in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &V)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v))
    }

    /// `count($map)`.
    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    /// `[] === $map`.
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// `CompiledClassMap`: `literals` (class name => class group id) and
/// `validators` (prefix => validators with their class group ids).
#[derive(Debug, Clone, Default)]
pub struct CompiledClassMap {
    /// `literals`.
    pub literals: OrderedMap<String>,
    /// `validators`.
    pub validators: OrderedMap<Vec<(Callable, String)>>,
}

/// `ClassMapCompiler`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ClassMapCompiler;

impl ClassMapCompiler {
    /// `ClassMapCompiler::compile($classGroups, $theme)`.
    pub fn compile(class_groups: &PhpArray, theme: &PhpArray) -> CompiledClassMap {
        let mut compiled_class_map = CompiledClassMap::default();

        let root = ClassMap.process_class_group(class_groups, theme);

        // The root group is unreachable: a class always has at least one part.
        Self::collect_validators(&root, "", &mut compiled_class_map);

        for (part, child) in &root.next_part {
            Self::collect(child, part, &mut compiled_class_map);
        }

        compiled_class_map
    }

    fn collect(node: &ClassPartObject, path: &str, compiled_class_map: &mut CompiledClassMap) {
        if let Some(class_group_id) = &node.class_group_id {
            compiled_class_map
                .literals
                .insert(path, class_group_id.clone());
        }

        Self::collect_validators(
            node,
            &format!("{path}{CLASS_PART_SEPARATOR}"),
            compiled_class_map,
        );

        for (part, child) in &node.next_part {
            Self::collect(
                child,
                &format!("{path}{CLASS_PART_SEPARATOR}{part}"),
                compiled_class_map,
            );
        }
    }

    fn collect_validators(
        node: &ClassPartObject,
        key: &str,
        compiled_class_map: &mut CompiledClassMap,
    ) {
        for validator in &node.validators {
            compiled_class_map
                .validators
                .entry_or_insert_with(key, Vec::new)
                .push((
                    validator.validator.clone(),
                    validator.class_group_id.clone(),
                ));
        }
    }
}

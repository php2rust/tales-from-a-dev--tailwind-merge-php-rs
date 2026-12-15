//! `SortModifiers`: sorts the modifiers whose order does not matter.
//!
//! Upstream: tales-from-a-dev/tailwind-merge-php src/Support/SortModifiers.php

use std::collections::HashMap;

use php_value::{Value, ops};

/// `SortModifiers`.
#[derive(Debug, Clone, Default)]
pub struct SortModifiers {
    modifier_weights: HashMap<String, usize>,
}

impl SortModifiers {
    /// `new SortModifiers($sensitiveModifiers)`.
    pub fn new(sensitive_modifiers: &[String]) -> Self {
        let modifier_weights = sensitive_modifiers
            .iter()
            .enumerate()
            .map(|(index, modifier)| (modifier.clone(), 1_000_000 + index))
            .collect();
        Self { modifier_weights }
    }

    /// `sort($modifiers)`: the order-sensitive modifiers (arbitrary ones
    /// and the configured ones) stay where they are, the others between
    /// them are sorted.
    pub fn sort(&self, modifiers: &[String]) -> Vec<String> {
        let mut sorted_modifiers = Vec::with_capacity(modifiers.len());
        let mut unsorted_modifiers: Vec<String> = Vec::new();

        for modifier in modifiers {
            let is_position_sensitive =
                modifier.starts_with('[') || self.modifier_weights.contains_key(modifier);

            if is_position_sensitive {
                php_sort(&mut unsorted_modifiers);
                sorted_modifiers.append(&mut unsorted_modifiers);

                sorted_modifiers.push(modifier.clone());
            } else {
                unsorted_modifiers.push(modifier.clone());
            }
        }

        php_sort(&mut unsorted_modifiers);
        sorted_modifiers.append(&mut unsorted_modifiers);

        sorted_modifiers
    }
}

/// `sort($strings)` (`SORT_REGULAR`: numeric strings compare as numbers).
fn php_sort(strings: &mut [String]) {
    strings.sort_by(|a, b| ops::compare(&Value::from(a.as_str()), &Value::from(b.as_str())));
}

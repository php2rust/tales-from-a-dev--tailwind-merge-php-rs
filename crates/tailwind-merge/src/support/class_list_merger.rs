//! `ClassListMerger`: merges a class list, keeping the last class of each
//! group of conflicting classes.
//!
//! Upstream: tales-from-a-dev/tailwind-merge-php src/Support/ClassListMerger.php

use std::collections::{HashMap, HashSet};
use std::mem;

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};

use super::class_group_utils::{ClassGroupUtils, string_list, string_lists};
use super::class_name_parser::{ClassNameParser, IMPORTANT_MODIFIER, MODIFIER_SEPARATOR};
use super::config::Configuration;
use super::sort_modifiers::SortModifiers;

const RESOLVED_CLASS_CACHE_LIMIT: usize = 5000;

/// A resolved class: `None` when the class is always kept, otherwise its
/// class id and the ids it puts in conflict, both prefixed with its
/// modifier id.
pub type ResolvedClass = Option<(String, Vec<String>)>;

/// `ClassListMerger`.
#[derive(Debug, Clone)]
pub struct ClassListMerger {
    parser: ClassNameParser,
    class_group_utils: ClassGroupUtils,
    sort_modifiers: SortModifiers,
    postfix_lookup_class_group_ids: HashSet<String>,
    resolved_class_cache: HashMap<String, ResolvedClass>,
    previous_resolved_class_cache: HashMap<String, ResolvedClass>,
    misses_since_full: usize,
}

fn array_of(configuration: &PhpArray, key: &str) -> PhpArray {
    match configuration.get(&Key::from(key)) {
        Some(Value::Array(array)) => array.clone(),
        _ => PhpArray::new(),
    }
}

impl ClassListMerger {
    /// `new ClassListMerger($configuration, $useDefaultClassMap)`.
    ///
    /// `use_default_class_map` only when `theme` and `classGroups` are the
    /// defaults.
    pub fn new(configuration: &Configuration, use_default_class_map: bool) -> Self {
        let prefix = match configuration.get(&Key::from("prefix")) {
            Some(Value::String(prefix)) => Some(prefix.to_string_lossy().into_owned()),
            _ => None,
        };
        Self {
            parser: ClassNameParser::new(prefix),
            class_group_utils: ClassGroupUtils::new(
                array_of(configuration, "theme"),
                array_of(configuration, "classGroups"),
                string_lists(configuration.get(&Key::from("conflictingClassGroups"))),
                string_lists(configuration.get(&Key::from("conflictingClassGroupModifiers"))),
                use_default_class_map,
            ),
            sort_modifiers: SortModifiers::new(&string_list(
                configuration.get(&Key::from("orderSensitiveModifiers")),
            )),
            postfix_lookup_class_group_ids: string_list(
                configuration.get(&Key::from("postfixLookupClassGroups")),
            )
            .into_iter()
            .collect(),
            resolved_class_cache: HashMap::new(),
            previous_resolved_class_cache: HashMap::new(),
            misses_since_full: 0,
        }
    }

    /// `$resolvedClassCache`, for tests.
    pub const fn resolved_class_cache(&self) -> &HashMap<String, ResolvedClass> {
        &self.resolved_class_cache
    }

    /// `$previousResolvedClassCache`, for tests.
    pub const fn previous_resolved_class_cache(&self) -> &HashMap<String, ResolvedClass> {
        &self.previous_resolved_class_cache
    }

    /// `merge($classList)`, or what a validator closure throws.
    pub fn merge(&mut self, class_list: &str) -> Result<String, Thrown> {
        let mut class_groups_in_conflict: HashSet<String> = HashSet::new();
        // preg_split('/\s+/', trim($classList), -1, PREG_SPLIT_NO_EMPTY):
        // PCRE `\s` without the `u` flag is ASCII whitespace plus VT.
        let class_names: Vec<&str> = class_list
            .trim_matches(|character| matches!(character, ' ' | '\t' | '\n' | '\r' | '\0' | '\x0B'))
            .split(is_pcre_space)
            .filter(|name| !name.is_empty())
            .collect();

        if class_names.is_empty() {
            return Ok(String::new());
        }

        let mut kept_class_names: Vec<&str> = Vec::new();

        for &class_name in class_names.iter().rev() {
            let resolved_class =
                if let Some(resolved_class) = self.resolved_class_cache.get(class_name) {
                    resolved_class.clone()
                } else {
                    let resolved_class = match self.previous_resolved_class_cache.get(class_name) {
                        Some(resolved_class) => resolved_class.clone(),
                        None => self.resolve(class_name)?,
                    };

                    if self.resolved_class_cache.len() < RESOLVED_CLASS_CACHE_LIMIT {
                        self.resolved_class_cache
                            .insert(class_name.to_owned(), resolved_class.clone());
                    } else {
                        self.misses_since_full += 1;
                        if self.misses_since_full >= RESOLVED_CLASS_CACHE_LIMIT {
                            self.previous_resolved_class_cache = mem::replace(
                                &mut self.resolved_class_cache,
                                HashMap::from([(class_name.to_owned(), resolved_class.clone())]),
                            );
                            self.misses_since_full = 0;
                        }
                    }

                    resolved_class
                };

            let Some((class_id, conflicting_class_ids)) = resolved_class else {
                kept_class_names.push(class_name);
                continue;
            };

            if class_groups_in_conflict.contains(&class_id) {
                continue;
            }

            class_groups_in_conflict.insert(class_id);
            class_groups_in_conflict.extend(conflicting_class_ids);

            kept_class_names.push(class_name);
        }

        kept_class_names.reverse();
        Ok(kept_class_names.join(" "))
    }

    fn resolve(&mut self, class_name: &str) -> Result<ResolvedClass, Thrown> {
        let parsed_class_name = self.parser.parse(class_name);

        if parsed_class_name.is_external {
            return Ok(None);
        }

        let modifiers = &parsed_class_name.modifiers;
        let base_class_name = parsed_class_name.base_class_name.as_str();

        let mut has_postfix_modifier = parsed_class_name.maybe_postfix_modifier_position.is_some();

        let class_group_id =
            if let Some(position) = parsed_class_name.maybe_postfix_modifier_position {
                // A byte offset: never slice by code points.
                let base_class_name_without_postfix =
                    base_class_name.get(..position).unwrap_or(base_class_name);
                let mut class_group_id = self
                    .class_group_utils
                    .get_class_group_id(base_class_name_without_postfix)?;

                let class_group_id_with_postfix = match &class_group_id {
                    Some(id) if self.postfix_lookup_class_group_ids.contains(id) => {
                        self.class_group_utils.get_class_group_id(base_class_name)?
                    }
                    _ => None,
                };

                if class_group_id_with_postfix.is_some()
                    && class_group_id_with_postfix != class_group_id
                {
                    class_group_id = class_group_id_with_postfix;
                    has_postfix_modifier = false;
                } else if class_group_id.is_none() {
                    class_group_id = self.class_group_utils.get_class_group_id(base_class_name)?;
                    if class_group_id.is_some() {
                        has_postfix_modifier = false;
                    }
                }

                class_group_id
            } else {
                self.class_group_utils.get_class_group_id(base_class_name)?
            };
        let Some(class_group_id) = class_group_id else {
            return Ok(None);
        };

        let variant_modifier = match modifiers.len() {
            0 => String::new(),
            1 => modifiers[0].clone(),
            _ => self.sort_modifiers.sort(modifiers).join(MODIFIER_SEPARATOR),
        };

        let modifier_id = if parsed_class_name.has_important_modifier {
            format!("{variant_modifier}{IMPORTANT_MODIFIER}")
        } else {
            variant_modifier
        };

        let conflicting_class_ids = self
            .class_group_utils
            .get_conflicting_class_group_ids(&class_group_id, has_postfix_modifier)
            .into_iter()
            .map(|group| format!("{modifier_id}{group}"))
            .collect();

        Ok(Some((
            format!("{modifier_id}{class_group_id}"),
            conflicting_class_ids,
        )))
    }
}

/// PCRE `\s` without the `u` flag: space, `\t`, `\n`, VT, `\f`, `\r`.
const fn is_pcre_space(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\n' | '\x0B' | '\x0C' | '\r')
}

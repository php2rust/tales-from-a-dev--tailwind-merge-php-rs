//! The value objects of the class map and the parser.
//!
//! Upstream: tales-from-a-dev/tailwind-merge-php src/ValueObjects/ClassPartObject.php src/ValueObjects/ClassValidatorObject.php src/ValueObjects/ParsedClassName.php src/ValueObjects/ThemeGetter.php

use std::collections::HashMap;

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Value};

use crate::validators::Callable;

/// `TalesFromADev\TailwindMerge\ValueObjects\ThemeGetter`.
pub const THEME_GETTER: &str = "TalesFromADev\\TailwindMerge\\ValueObjects\\ThemeGetter";

/// `ClassPartObject`: a node of the class map trie.
#[derive(Debug, Clone, Default)]
pub struct ClassPartObject {
    /// `$nextPart`: the child nodes, in insertion order.
    pub next_part: Vec<(String, Self)>,
    index: HashMap<String, usize>,
    /// `$validators`.
    pub validators: Vec<ClassValidatorObject>,
    /// `$classGroupId`.
    pub class_group_id: Option<String>,
}

impl ClassPartObject {
    /// `$nextPart[$part] ?? null`.
    pub fn next(&self, part: &str) -> Option<&Self> {
        self.index.get(part).map(|&i| &self.next_part[i].1)
    }

    /// `$nextPart[$part] ??= new ClassPartObject()`.
    pub fn next_or_insert(&mut self, part: &str) -> &mut Self {
        let i = if let Some(&i) = self.index.get(part) {
            i
        } else {
            self.next_part.push((part.to_owned(), Self::default()));
            let i = self.next_part.len() - 1;
            self.index.insert(part.to_owned(), i);
            i
        };
        &mut self.next_part[i].1
    }
}

/// `ClassValidatorObject`.
#[derive(Debug, Clone)]
pub struct ClassValidatorObject {
    /// `$classGroupId`.
    pub class_group_id: String,
    /// `$validator`.
    pub validator: Callable,
}

/// `ParsedClassName`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "upstream's value object fields"
)]
pub struct ParsedClassName {
    /// `$modifiers`.
    pub modifiers: Vec<String>,
    /// `$hasImportantModifier`.
    pub has_important_modifier: bool,
    /// `$baseClassName`.
    pub base_class_name: String,
    /// `$maybePostfixModifierPosition`: a byte offset.
    pub maybe_postfix_modifier_position: Option<usize>,
    /// `$isExternal`.
    pub is_external: bool,
}

/// `ThemeGetter`: a reference to a theme scale in a class definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeGetter {
    /// `$key`.
    pub key: String,
}

impl ThemeGetter {
    /// `new ThemeGetter($key)`.
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into() }
    }

    /// `get($theme)`: the scale, `[]` when the theme has none.
    pub fn get(&self, theme: &PhpArray) -> PhpArray {
        match theme.get(&Key::from(self.key.as_str())) {
            Some(Value::Array(scale)) => scale.clone(),
            _ => PhpArray::new(),
        }
    }
}

impl PhpObject for ThemeGetter {
    fn class(&self) -> &str {
        THEME_GETTER
    }

    fn properties(&self) -> PhpArray {
        let mut properties = PhpArray::new();
        properties.insert("key", Value::from(self.key.as_str()));
        properties
    }
}

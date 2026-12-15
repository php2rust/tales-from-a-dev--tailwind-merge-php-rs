//! `ClassNameParser`: splits a class name into modifiers, the important
//! modifier and the base class name.
//!
//! Upstream: tales-from-a-dev/tailwind-merge-php src/Support/ClassNameParser.php

use crate::value_objects::ParsedClassName;

/// `ClassNameParser::MODIFIER_SEPARATOR`.
pub const MODIFIER_SEPARATOR: &str = ":";
/// `ClassNameParser::IMPORTANT_MODIFIER`.
pub const IMPORTANT_MODIFIER: &str = "!";

/// `ClassNameParser`.
#[derive(Debug, Clone, Default)]
pub struct ClassNameParser {
    prefix: Option<String>,
}

impl ClassNameParser {
    /// `new ClassNameParser($prefix)`.
    pub const fn new(prefix: Option<String>) -> Self {
        Self { prefix }
    }

    /// `parse($className)`.
    pub fn parse(&self, class_name: &str) -> ParsedClassName {
        let mut class_name = class_name;
        if let Some(prefix) = self.prefix.as_deref().filter(|prefix| !prefix.is_empty()) {
            let full_prefix = format!("{prefix}{MODIFIER_SEPARATOR}");

            let Some(rest) = class_name.strip_prefix(&full_prefix) else {
                return ParsedClassName {
                    modifiers: Vec::new(),
                    has_important_modifier: false,
                    base_class_name: class_name.to_owned(),
                    maybe_postfix_modifier_position: None,
                    is_external: true,
                };
            };

            class_name = rest;
        }

        let bytes = class_name.as_bytes();
        let mut modifiers = Vec::new();

        let mut parent_depth: i64 = 0;
        let mut bracket_depth: i64 = 0;
        let mut modifier_start = 0;
        let mut postfix_modifier_position: Option<usize> = None;

        for (index, &current_character) in bytes.iter().enumerate() {
            if !matches!(current_character, b':' | b'/' | b'[' | b']' | b'(' | b')') {
                continue;
            }

            if bracket_depth == 0 && parent_depth == 0 {
                if current_character == b':' {
                    modifiers.push(substr(bytes, modifier_start, index));
                    modifier_start = index + 1;

                    continue;
                }

                if current_character == b'/' {
                    postfix_modifier_position = Some(index);

                    continue;
                }
            }

            match current_character {
                b'[' => bracket_depth += 1,
                b']' => bracket_depth -= 1,
                b'(' => parent_depth += 1,
                b')' => parent_depth -= 1,
                _ => {}
            }
        }

        let base_with_important = if modifiers.is_empty() {
            bytes
        } else {
            &bytes[modifier_start..]
        };

        // The trailing `!` wins over the legacy leading one: `!p-2!` strips
        // only the suffix.
        let has_trailing_important_modifier = base_with_important.ends_with(b"!");
        let has_leading_important_modifier =
            !has_trailing_important_modifier && base_with_important.starts_with(b"!");

        let base_class_name = if has_trailing_important_modifier {
            &base_with_important[..base_with_important.len() - 1]
        } else if has_leading_important_modifier {
            &base_with_important[1..]
        } else {
            base_with_important
        };

        let has_important_modifier =
            has_trailing_important_modifier || has_leading_important_modifier;

        // Stripping a leading `!` shifts the postfix offset left by one.
        // (`$postfixModifierPosition &&`: an offset of 0 counts as none.)
        let maybe_postfix_modifier_position = postfix_modifier_position
            .filter(|&position| position != 0 && position > modifier_start)
            .map(|position| {
                position - modifier_start - usize::from(has_leading_important_modifier)
            });

        ParsedClassName {
            modifiers,
            has_important_modifier,
            base_class_name: String::from_utf8_lossy(base_class_name).into_owned(),
            maybe_postfix_modifier_position,
            is_external: false,
        }
    }
}

/// `substr($bytes, $start, $end - $start)`, as a string.
fn substr(bytes: &[u8], start: usize, end: usize) -> String {
    String::from_utf8_lossy(&bytes[start..end]).into_owned()
}

//! `ClassMap`: the trie of class name parts built from the class groups.
//!
//! Upstream: tales-from-a-dev/tailwind-merge-php src/Support/ClassMap.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::validators::Callable;
use crate::value_objects::{ClassPartObject, ClassValidatorObject, ThemeGetter};

/// `ClassMap::CLASS_PART_SEPARATOR`.
pub const CLASS_PART_SEPARATOR: &str = "-";

/// `ClassMap`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ClassMap;

/// `(string) $key`.
pub fn key_string(key: &Key) -> String {
    String::from_utf8_lossy(&key.bytes()).into_owned()
}

impl ClassMap {
    /// `processClassGroup($classGroups, $theme)`.
    #[expect(
        clippy::unused_self,
        reason = "an instance method upstream: `(new ClassMap())->processClassGroup(...)`"
    )]
    pub fn process_class_group(self, class_groups: &PhpArray, theme: &PhpArray) -> ClassPartObject {
        let mut class_part_object = ClassPartObject::default();

        for (class_group_id, class_group) in class_groups.iter() {
            if let Value::Array(class_group) = class_group {
                Self::process_classes_recursively(
                    class_group,
                    &mut class_part_object,
                    &key_string(class_group_id),
                    theme,
                );
            }
        }

        class_part_object
    }

    fn process_classes_recursively(
        class_group: &PhpArray,
        class_part_object: &mut ClassPartObject,
        class_group_id: &str,
        theme: &PhpArray,
    ) {
        for class_definition in class_group.values() {
            Self::process_class_definition(
                class_definition,
                class_part_object,
                class_group_id,
                theme,
            );
        }
    }

    fn process_class_definition(
        class_definition: &Value,
        class_part_object: &mut ClassPartObject,
        class_group_id: &str,
        theme: &PhpArray,
    ) {
        if let Value::String(definition) = class_definition {
            Self::process_string_definition(
                &definition.to_string_lossy(),
                class_part_object,
                class_group_id,
            );
            return;
        }

        if let Some(theme_getter) = class_definition
            .as_object()
            .and_then(|object| object.downcast_ref::<ThemeGetter>())
        {
            Self::process_classes_recursively(
                &theme_getter.get(theme),
                class_part_object,
                class_group_id,
                theme,
            );
            return;
        }

        if let Some(callable) = Callable::of(class_definition) {
            class_part_object.validators.push(ClassValidatorObject {
                class_group_id: class_group_id.to_owned(),
                validator: callable,
            });
            return;
        }

        if let Value::Array(definition) = class_definition {
            Self::process_object_definition(definition, class_part_object, class_group_id, theme);
        }
    }

    fn process_string_definition(
        class_definition: &str,
        class_part_object: &mut ClassPartObject,
        class_group_id: &str,
    ) {
        let class_part_object_to_edit = if class_definition.is_empty() {
            class_part_object
        } else {
            Self::get_part(class_part_object, class_definition)
        };
        class_part_object_to_edit.class_group_id = Some(class_group_id.to_owned());
    }

    fn process_object_definition(
        class_definition: &PhpArray,
        class_part_object: &mut ClassPartObject,
        class_group_id: &str,
        theme: &PhpArray,
    ) {
        for (key, class_group) in class_definition.iter() {
            let (Key::Str(key), Value::Array(class_group)) = (key, class_group) else {
                continue;
            };

            Self::process_classes_recursively(
                class_group,
                Self::get_part(class_part_object, &key.to_string_lossy()),
                class_group_id,
                theme,
            );
        }
    }

    fn get_part<'a>(
        class_part_object: &'a mut ClassPartObject,
        path: &str,
    ) -> &'a mut ClassPartObject {
        let mut current_class_part_object = class_part_object;

        for path_part in path.split(CLASS_PART_SEPARATOR) {
            current_class_part_object = current_class_part_object.next_or_insert(path_part);
        }

        current_class_part_object
    }
}

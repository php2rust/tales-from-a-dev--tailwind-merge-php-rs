//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/ClassMapTest.php
//!
//! The expected first parts are upstream's literal array, copied to
//! `tests/data/class_map_first_parts.json`.

use std::collections::BTreeMap;

use php2rs_compatibility_tools::value::{Key, Value};
use php2rs_tales_from_a_dev_tailwind_merge_php::support::class_map::ClassMap;
use php2rs_tales_from_a_dev_tailwind_merge_php::support::config::Config;
use php2rs_tales_from_a_dev_tailwind_merge_php::value_objects::ClassPartObject;

use crate::support::read_json;

#[test]
fn testClassMapHasCorrectClassGroups() {
    let configuration = Config::get_default_config();
    let array = |key: &str| match configuration.get(&Key::from(key)) {
        Some(Value::Array(array)) => array.clone(),
        other => panic!("{key}: {other:?}"),
    };

    let class_part_object = ClassMap.process_class_group(&array("classGroups"), &array("theme"));

    let class_groups_by_first_part: BTreeMap<String, Vec<String>> = class_part_object
        .next_part
        .iter()
        .map(|(part, class_part)| {
            let mut class_groups = get_class_groups_in_class_part(class_part);
            class_groups.sort();
            (part.clone(), class_groups)
        })
        .collect();

    assert_eq!(None, class_part_object.class_group_id);
    assert_eq!(1, class_part_object.validators.len());
    assert_eq!(
        "container-named",
        class_part_object.validators[0].class_group_id
    );

    let expected: BTreeMap<String, Vec<String>> =
        serde_json::from_value(read_json("class_map_first_parts.json")).unwrap();
    assert_eq!(expected, class_groups_by_first_part);
}

fn get_class_groups_in_class_part(class_part: &ClassPartObject) -> Vec<String> {
    let mut class_groups = Vec::new();

    if let Some(class_group_id) = &class_part.class_group_id {
        class_groups.push(class_group_id.clone());
    }

    for validator in &class_part.validators {
        class_groups.push(validator.class_group_id.clone());
    }

    for (_, next_class_part) in &class_part.next_part {
        class_groups.extend(get_class_groups_in_class_part(next_class_part));
    }

    // array_unique(): the first of each value, in order.
    let mut unique = Vec::new();
    for class_group in class_groups {
        if !unique.contains(&class_group) {
            unique.push(class_group);
        }
    }
    unique
}

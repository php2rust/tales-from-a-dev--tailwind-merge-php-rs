//! Generated class lists, compared with PHP
//! (`oracle/recorders/merge_generated.php`).
//!
//! Upstream: none

use std::collections::HashMap;

use php2rs_compatibility_tools::value::object::Closure;
use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_tales_from_a_dev_tailwind_merge_php::validators::Validator;
use php2rs_tales_from_a_dev_tailwind_merge_php::{Error, TailwindMerge};
use serde_json::json;

use crate::support::{config, read_json};

/// The configurations of the recorder.
fn mergers() -> HashMap<&'static str, TailwindMerge> {
    let mut groups = config(&json!({
        "classGroups": {
            "mine": [],
            "p": ["pad"],
            "font-size": [{"size": [{"$theme": "text"}, "q"]}],
        },
        "conflictingClassGroups": {"mine": ["p", "m"], "p": ["mine"]},
        "conflictingClassGroupModifiers": {"mine": ["display"]},
        "orderSensitiveModifiers": ["first", "9"],
        "postfixLookupClassGroups": ["mine"],
        "cacheSize": 0,
    }));
    let mut parts = PhpArray::new();
    parts.push(Value::from("a")).unwrap();
    parts.push(Value::from("b-c")).unwrap();
    parts.push(Validator::IntegerValidator.callable()).unwrap();
    let mut mine = PhpArray::new();
    mine.push(Value::from("mine")).unwrap();
    let mut object = PhpArray::new();
    object.insert("mine", Value::Array(parts));
    mine.push(Value::Array(object)).unwrap();
    let Some(Value::Array(mut class_groups)) = groups.get(&Key::from("classGroups")).cloned()
    else {
        panic!("no class groups");
    };
    class_groups.insert("mine", Value::Array(mine));
    groups.insert("classGroups", Value::Array(class_groups));

    HashMap::from([
        ("default", TailwindMerge::default()),
        (
            "prefix",
            TailwindMerge::new(config(&json!({"prefix": "tw"})), None),
        ),
        (
            "theme",
            TailwindMerge::new(
                config(&json!({"theme": {
                    "spacing": ["big", "huge-1"],
                    "color": ["brand"],
                    "text": [{"x": ["", "y"]}],
                }})),
                None,
            ),
        ),
        ("groups", TailwindMerge::new(groups, None)),
        (
            "replaced",
            TailwindMerge::new(
                config(&json!({
                    "theme": [],
                    "classGroups": {"display": ["none"], "only": ["only", {"on": ["", "ly"]}]},
                    "conflictingClassGroups": {"only": ["w"]},
                    "prefix": "",
                })),
                None,
            ),
        ),
    ])
}

#[test]
fn generated_class_lists_merge_as_in_php() {
    let mergers = mergers();
    let cases = read_json("merge_generated.json");
    let differences: Vec<String> = cases
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|case| {
            let [name, input, expected] = [0, 1, 2].map(|index| case[index].as_str().unwrap());
            let result = mergers[name].merge_strs(&[input]).unwrap();
            (result != expected)
                .then(|| format!("{name} {input:?}\n  PHP  {expected:?}\n  Rust {result:?}"))
        })
        .collect();
    assert!(
        differences.is_empty(),
        "{} differences\n{}",
        differences.len(),
        differences[..differences.len().min(12)].join("\n")
    );
}

/// PHP 8.4.27: the exception of a validator leaves `merge()`, and the class
/// is examined again in the next call.
#[test]
fn an_exception_of_a_validator_leaves_merge() {
    let mut definitions = PhpArray::new();
    definitions
        .push(Closure::throwing_object(|_| {
            Err(Thrown::new("LogicException", "no", 0))
        }))
        .unwrap();
    let mut class_groups = PhpArray::new();
    class_groups.insert("mine", Value::Array(definitions));
    let mut configuration = PhpArray::new();
    configuration.insert("classGroups", Value::Array(class_groups));
    let merger = TailwindMerge::new(configuration, None);
    for _ in 0..2 {
        let Err(Error::Validator(thrown)) = merger.merge_strs(&["unknown"]) else {
            panic!("no exception");
        };
        assert_eq!("LogicException", thrown.class);
    }
    assert_eq!("p-2", merger.merge_strs(&["p-1 p-2"]).unwrap());
}

/// PHP 8.4.27 sorts these in the same way; the comparison has a cycle
/// (`10 < 9a < 9e0 < 10`), which must not be a panic.
#[test]
fn many_numeric_modifiers_do_not_panic() {
    let modifiers = "10:9a:9e0:".repeat(40);
    let input = format!("{modifiers}p-1 {modifiers}p-2");
    assert_eq!(
        format!("{modifiers}p-2"),
        TailwindMerge::default().merge_strs(&[&input]).unwrap()
    );
}

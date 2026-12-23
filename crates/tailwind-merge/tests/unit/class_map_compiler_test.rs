//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/ClassMapCompilerTest.php
//!
//! `DefaultClassMap::LITERALS`/`VALIDATORS` are the map recorded from PHP
//! (`default_class_map()`). `ClassMapCompiler::toSource()` writes PHP
//! source, which this port does not generate: the third assertion of
//! testDefaultClassMapIsUpToDate and testToSourceRejectsClosures are left
//! out (see the crate README).

use php_value::object::Closure;
use php_value::{Key, PhpArray, Thrown, Value};
use tailwind_merge::support::class_group_utils::{ClassGroupUtils, string_lists};
use tailwind_merge::support::class_map::ClassMap;
use tailwind_merge::support::class_map_compiler::{ClassMapCompiler, CompiledClassMap};
use tailwind_merge::support::config::{Config, Configuration};
use tailwind_merge::support::default_class_map::default_class_map;
use tailwind_merge::validators::{Callable, Validator};
use tailwind_merge::value_objects::ClassPartObject;

fn array(configuration: &Configuration, key: &str) -> PhpArray {
    match configuration.get(&Key::from(key)) {
        Some(Value::Array(array)) => array.clone(),
        other => panic!("{key}: {other:?}"),
    }
}

/// `[$validator, $classGroupId]` lists, the validator by class name.
fn validators(map: &CompiledClassMap) -> Vec<(String, Vec<(String, String)>)> {
    map.validators
        .iter()
        .map(|(path, entries)| {
            (
                path.to_owned(),
                entries
                    .iter()
                    .map(|(callable, class_group_id)| {
                        let name = match callable {
                            Callable::Validator(validator) => validator.class(),
                            Callable::Closure(_) => "Closure".to_owned(),
                        };
                        (name, class_group_id.clone())
                    })
                    .collect(),
            )
        })
        .collect()
}

fn literals(map: &CompiledClassMap) -> Vec<(String, String)> {
    map.literals
        .iter()
        .map(|(path, id)| (path.to_owned(), id.clone()))
        .collect()
}

#[test]
fn testDefaultClassMapIsUpToDate() {
    let configuration = Config::get_default_config();
    let compiled_class_map = ClassMapCompiler::compile(
        &array(&configuration, "classGroups"),
        &array(&configuration, "theme"),
    );

    assert_eq!(
        literals(default_class_map()),
        literals(&compiled_class_map),
        "Run `composer compile:class-map`."
    );
    assert_eq!(
        validators(default_class_map()),
        validators(&compiled_class_map),
        "Run `composer compile:class-map`."
    );
}

#[test]
fn testCompiledLookupMatchesTrieWalk() {
    let configuration = Config::get_default_config();
    let root = ClassMap.process_class_group(
        &array(&configuration, "classGroups"),
        &array(&configuration, "theme"),
    );

    let mut precompiled = class_group_utils(&configuration, true);
    let mut runtime = class_group_utils(&configuration, false);

    for class_name in sample_class_names() {
        let expected = walk(&root, &class_name);
        assert_eq!(
            expected,
            precompiled.get_class_group_id(&class_name).unwrap(),
            "{class_name}"
        );
        assert_eq!(
            expected,
            runtime.get_class_group_id(&class_name).unwrap(),
            "{class_name}"
        );
    }
}

#[test]
fn testRuntimeCompilationKeepsCustomValidators() {
    let is_hero = Closure::object(|args| {
        Value::Bool(
            matches!(args.first(), Some(Value::String(value)) if value.as_bytes() == b"hero"),
        )
    });

    let mut text = PhpArray::new();
    text.push(is_hero.clone()).unwrap();
    text.push(Validator::NumberValidator.callable()).unwrap();
    let mut definition = PhpArray::new();
    definition.insert("text", Value::Array(text));
    let mut group = PhpArray::new();
    group.push(Value::Array(definition)).unwrap();
    let mut class_groups = PhpArray::new();
    class_groups.insert("font-size", Value::Array(group));

    let compiled_class_map = ClassMapCompiler::compile(&class_groups, &PhpArray::new());

    let entries = compiled_class_map.validators.get("text-").unwrap();
    assert_eq!(2, entries.len());
    assert!(
        matches!(&entries[0], (Callable::Closure(closure), id) if closure.identical(&is_hero) && id == "font-size")
    );
    assert!(
        matches!(&entries[1], (Callable::Validator(Validator::NumberValidator), id) if id == "font-size")
    );

    let mut class_group_utils = ClassGroupUtils::new(
        PhpArray::new(),
        class_groups,
        string_lists(None),
        string_lists(None),
        false,
    );

    assert_eq!(
        Some("font-size".to_owned()),
        class_group_utils.get_class_group_id("text-hero").unwrap()
    );
    assert_eq!(
        Some("font-size".to_owned()),
        class_group_utils.get_class_group_id("text-2").unwrap()
    );
    assert_eq!(
        None,
        class_group_utils
            .get_class_group_id("text-villain")
            .unwrap()
    );
}

/// What a validator closure throws comes out, and is not cached.
#[test]
fn a_validator_closure_that_throws() {
    let validator = Closure::throwing_object(|_| Err(Thrown::new("Exception", "For test.", 0)));
    let mut text = PhpArray::new();
    text.push(validator).unwrap();
    let mut definition = PhpArray::new();
    definition.insert("text", Value::Array(text));
    let mut group = PhpArray::new();
    group.push(Value::Array(definition)).unwrap();
    let mut class_groups = PhpArray::new();
    class_groups.insert("font-size", Value::Array(group));
    let mut class_group_utils = ClassGroupUtils::new(
        PhpArray::new(),
        class_groups,
        string_lists(None),
        string_lists(None),
        false,
    );

    for _ in 0..2 {
        let thrown = class_group_utils.get_class_group_id("text-hero");
        assert_eq!(Err(Thrown::new("Exception", "For test.", 0)), thrown);
    }
}

fn class_group_utils(
    configuration: &Configuration,
    use_default_class_map: bool,
) -> ClassGroupUtils {
    ClassGroupUtils::new(
        array(configuration, "theme"),
        array(configuration, "classGroups"),
        string_lists(configuration.get(&Key::from("conflictingClassGroups"))),
        string_lists(configuration.get(&Key::from("conflictingClassGroupModifiers"))),
        use_default_class_map,
    )
}

/// Every literal, negated, with an unknown tail, and with values that only
/// validators accept.
fn sample_class_names() -> Vec<String> {
    let mut class_names = Vec::new();

    for (literal, _) in default_class_map().literals.iter() {
        class_names.extend([
            literal.to_owned(),
            format!("-{literal}"),
            format!("{literal}-unknown"),
            format!("{literal}-"),
        ]);
    }

    for (prefix, _) in default_class_map().validators.iter() {
        for value in [
            "1",
            "2.5",
            "1/2",
            "px",
            "lg",
            "2xl",
            "50%",
            "red-500",
            "[10px]",
            "[length:var(--x)]",
            "[#fff]",
            "[url(/a.png)]",
            "(--x)",
            "(length:--x)",
            "unknown",
            "",
        ] {
            class_names.extend([format!("{prefix}{value}"), format!("-{prefix}{value}")]);
        }
    }

    class_names.extend(
        [
            "-",
            "--",
            "@container",
            "@container/main",
            "[color:red]",
            "p--1",
        ]
        .map(str::to_owned),
    );

    class_names
}

/// The trie walk `ClassGroupUtils` used before the class map was compiled,
/// ported from upstream's getGroupRecursive.
fn walk(root: &ClassPartObject, class_name: &str) -> Option<String> {
    if class_name.starts_with('[') && class_name.ends_with(']') {
        let colon_index = class_name.find(':');
        return match colon_index {
            None | Some(1) => None,
            Some(colon_index) => Some(format!("arbitrary..{}", &class_name[1..colon_index])),
        };
    }

    let class_parts: Vec<&str> = class_name.split('-').collect();

    walk_recursive(
        &class_parts,
        usize::from(class_parts[0].is_empty() && class_parts.len() > 1),
        root,
    )
}

fn walk_recursive(
    class_parts: &[&str],
    start_index: usize,
    class_part_object: &ClassPartObject,
) -> Option<String> {
    if class_parts.len() == start_index {
        return class_part_object.class_group_id.clone();
    }

    let next = class_part_object.next(class_parts[start_index]);
    let class_group_id = next.and_then(|next| walk_recursive(class_parts, start_index + 1, next));

    if class_group_id.is_some() {
        return class_group_id;
    }

    let class_rest = class_parts[start_index..].join("-");

    class_part_object
        .validators
        .iter()
        .find(|validator| validator.validator.call(&class_rest).unwrap())
        .map(|validator| validator.class_group_id.clone())
}

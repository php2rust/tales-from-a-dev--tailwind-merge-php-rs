//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/UpstreamClassMapTest.php
//!
//! Compares the default configuration with the JS tailwind-merge it ports,
//! as flattened by upstream's tests/Fixtures/tailwind-merge/generate.mjs
//! (the fixture is copied to tests/data/class-map.json).

use php2rs_compatibility_tools::value::Key;
use php2rs_tales_from_a_dev_tailwind_merge_php::support::config::Config;
use php2rs_tales_from_a_dev_tailwind_merge_php::support::default_class_map::default_class_map;
use php2rs_tales_from_a_dev_tailwind_merge_php::validators::Callable;
use serde_json::{Map, Value as Json, json};

use crate::support::{read_json, to_json};

fn upstream() -> Json {
    read_json("class-map.json")
}

#[test]
fn testLiteralsMatchUpstream() {
    let literals: Map<String, Json> = default_class_map()
        .literals
        .iter()
        .map(|(path, id)| (path.to_owned(), json!(id)))
        .collect();

    assert_same_map(&upstream()["literals"], &Json::Object(literals));
}

#[test]
fn testValidatorsMatchUpstream() {
    let validators: Map<String, Json> = default_class_map()
        .validators
        .iter()
        .map(|(path, entries)| {
            let entries: Vec<Json> = entries
                .iter()
                .map(|(callable, class_group_id)| match callable {
                    Callable::Validator(validator) => {
                        json!([upstream_validator_name(&validator.class()), class_group_id])
                    }
                    Callable::Closure(_) => panic!("the default class map holds no closure"),
                })
                .collect();
            (path.to_owned(), Json::Array(entries))
        })
        .collect();

    assert_same_map(&upstream()["validators"], &Json::Object(validators));
}

#[test]
fn testConflictsMatchUpstream() {
    let configuration = Config::get_default_config();
    let get = |key: &str| to_json(configuration.get(&Key::from(key)).unwrap());
    let upstream = upstream();

    assert_same_map(
        &upstream["conflictingClassGroups"],
        &get("conflictingClassGroups"),
    );
    assert_same_map(
        &upstream["conflictingClassGroupModifiers"],
        &get("conflictingClassGroupModifiers"),
    );
    assert_eq!(
        upstream["orderSensitiveModifiers"],
        get("orderSensitiveModifiers")
    );
    assert_eq!(
        upstream["postfixLookupClassGroups"],
        get("postfixLookupClassGroups")
    );
}

/// `ArbitraryValueLengthValidator` is upstream's `isArbitraryLength`, and so on.
fn upstream_validator_name(validator_class: &str) -> String {
    let short = validator_class.rsplit('\\').next().unwrap();
    let name = short.strip_suffix("Validator").unwrap();

    if name == "ArbitraryValue" {
        return "isArbitraryValue".to_owned();
    }

    name.strip_prefix("ArbitraryValue")
        .map_or_else(|| format!("is{name}"), |rest| format!("isArbitrary{rest}"))
}

/// Key by key, so a failure names the entry instead of dumping two maps.
fn assert_same_map(expected: &Json, actual: &Json) {
    let expected = expected.as_object().unwrap();
    let actual = actual.as_object().unwrap();

    for (key, value) in expected {
        assert_eq!(
            value,
            actual.get(key).unwrap_or(&Json::Null),
            "\"{key}\" differs from tailwind-merge"
        );
    }

    let extra: Vec<&String> = actual
        .keys()
        .filter(|key| !expected.contains_key(*key))
        .collect();
    assert!(
        extra.is_empty(),
        "Entries tailwind-merge does not have: {extra:?}"
    );
}

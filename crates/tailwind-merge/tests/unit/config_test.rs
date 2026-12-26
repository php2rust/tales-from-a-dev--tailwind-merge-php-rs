//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/ConfigTest.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use php2rs_tales_from_a_dev_tailwind_merge_php::TailwindMerge;
use php2rs_tales_from_a_dev_tailwind_merge_php::support::config::Config;
use serde_json::json;

use crate::support::{ResetConfig, config, to_json};

fn class_groups(configuration: &PhpArray) -> PhpArray {
    match configuration.get(&Key::from("classGroups")) {
        Some(Value::Array(class_groups)) => class_groups.clone(),
        other => panic!("no classGroups: {other:?}"),
    }
}

#[test]
fn testMergedConfigIsIdempotent() {
    let _tear_down = ResetConfig;
    Config::set_additional_config(config(
        &json!({"classGroups": {"my-group": ["foo", "bar"]}}),
    ));

    let first = Value::Array(Config::get_merged_config());

    for _i in 0..5 {
        assert!(first.identical(&Value::Array(Config::get_merged_config())));
    }
}

#[test]
fn testRepeatedConstructionDoesNotDuplicateCustomEntries() {
    let _tear_down = ResetConfig;
    let configuration = config(&json!({"classGroups": {"my-group": ["foo", "bar"]}}));

    for _i in 0..5 {
        TailwindMerge::new(configuration.clone(), None);
    }

    assert_eq!(
        json!(["foo", "bar"]),
        to_json(
            class_groups(&Config::get_merged_config())
                .get(&Key::from("my-group"))
                .unwrap()
        )
    );
}

#[test]
fn testRepeatedConstructionKeepsMergeBehaviourStable() {
    let _tear_down = ResetConfig;
    let configuration = config(&json!({"classGroups": {"my-group": ["foo", "bar"]}}));

    let first = TailwindMerge::new(configuration.clone(), None)
        .merge_strs(&["foo bar"])
        .unwrap();
    let last = TailwindMerge::new(configuration, None)
        .merge_strs(&["foo bar"])
        .unwrap();

    assert_eq!(first, last);
}

#[test]
fn testResetRestoresDefaultConfig() {
    let _tear_down = ResetConfig;
    Config::set_additional_config(config(&json!({"classGroups": {"my-group": ["foo"]}})));
    assert!(
        class_groups(&Config::get_merged_config())
            .get(&Key::from("my-group"))
            .is_some()
    );

    Config::reset();

    let merged_config = Config::get_merged_config();
    assert!(
        class_groups(&merged_config)
            .get(&Key::from("my-group"))
            .is_none()
    );

    // getDefaultConfig() allocates fresh ThemeGetter and validator closures
    // on every call, so the two arrays are never identical -- compare shape.
    let default_config = Config::get_default_config();
    assert_eq!(
        default_config.keys().collect::<Vec<_>>(),
        merged_config.keys().collect::<Vec<_>>()
    );
    assert_eq!(
        class_groups(&default_config)
            .keys()
            .cloned()
            .collect::<Vec<_>>(),
        class_groups(&merged_config)
            .keys()
            .cloned()
            .collect::<Vec<_>>()
    );
}

#[test]
fn testChangedAdditionalConfigInvalidatesTheMemo() {
    let _tear_down = ResetConfig;
    Config::set_additional_config(config(&json!({"prefix": "tw"})));
    assert_eq!(
        json!("tw"),
        to_json(
            Config::get_merged_config()
                .get(&Key::from("prefix"))
                .unwrap()
        )
    );

    Config::set_additional_config(config(&json!({"prefix": "other"})));
    assert_eq!(
        json!("other"),
        to_json(
            Config::get_merged_config()
                .get(&Key::from("prefix"))
                .unwrap()
        )
    );
}

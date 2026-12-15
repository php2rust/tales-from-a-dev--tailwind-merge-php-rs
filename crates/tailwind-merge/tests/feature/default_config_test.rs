//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/DefaultConfigTest.php

use php_value::{Key, Value};
use serde_json::json;
use tailwind_merge::support::config::Config;

use crate::support::to_json;

#[test]
fn testDefaultConfigHasCorrectTypes() {
    let default_config = Config::get_default_config();

    assert!(default_config.get(&Key::from("nonExistent")).is_none());

    assert!(matches!(
        default_config.get(&Key::from("cacheSize")),
        Some(Value::Int(500))
    ));

    assert!(matches!(
        default_config.get(&Key::from("prefix")),
        Some(Value::Null)
    ));

    assert!(matches!(
        default_config.get(&Key::from("classGroups")),
        Some(Value::Array(_))
    ));

    assert!(matches!(
        default_config.get(&Key::from("conflictingClassGroups")),
        Some(Value::Array(_))
    ));

    assert_eq!(
        json!({"font-size": ["leading"]}),
        to_json(
            default_config
                .get(&Key::from("conflictingClassGroupModifiers"))
                .unwrap()
        )
    );

    assert_eq!(
        json!([
            "*",
            "**",
            "after",
            "backdrop",
            "before",
            "details-content",
            "file",
            "first-letter",
            "first-line",
            "marker",
            "placeholder",
            "selection",
        ]),
        to_json(
            default_config
                .get(&Key::from("orderSensitiveModifiers"))
                .unwrap()
        )
    );
}

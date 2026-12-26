//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/ThemeTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::TailwindMerge;
use rstest::rstest;
use serde_json::json;

use crate::support::config;

#[rstest]
#[case::_0("p-3 p-my-space p-my-margin", "p-my-space p-my-margin")]
#[case::_1("leading-3 leading-my-space leading-my-leading", "leading-my-leading")]
#[case::_2("leading-my-leading leading-none", "leading-none")]
#[case::_3("leading-none leading-my-leading", "leading-my-leading")]
#[case::_4("leading-4 leading-none", "leading-none")]
fn testThemeScaleCanBeExtendedCorrectly(#[case] input: &str, #[case] output: &str) {
    let instance = TailwindMerge::new(
        config(&json!({
            "theme": {
                "spacing": ["my-space"],
                "leading": ["my-leading"],
            },
        })),
        None,
    );

    assert_eq!(output, instance.merge_strs(&[input]).unwrap());
}

#[rstest]
#[case::_0("p-3 p-hello p-hallo", "p-3 p-hello p-hallo")]
#[case::_1("px-3 px-hello px-hallo", "px-hallo")]
fn testThemeObjectCanBeExtendedCorrectly(#[case] input: &str, #[case] output: &str) {
    let instance = TailwindMerge::new(
        config(&json!({
            "theme": {
                "my-theme": ["hallo", "hello"],
            },
            "classGroups": {
                "px": [{"px": [{"$theme": "my-theme"}]}],
            },
        })),
        None,
    );

    assert_eq!(output, instance.merge_strs(&[input]).unwrap());
}

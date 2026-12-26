//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/ModifiersTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::TailwindMerge;
use rstest::rstest;
use serde_json::json;

use crate::support::{config, merge};

#[rstest]
#[case::_0("hover:block hover:inline", "hover:inline")]
#[case::_1("hover:block hover:focus:inline", "hover:block hover:focus:inline")]
#[case::_2(
    "hover:block hover:focus:inline focus:hover:inline",
    "hover:block focus:hover:inline"
)]
#[case::_3("focus-within:inline focus-within:block", "focus-within:block")]
fn testItHandlesConflictsAcrossPrefixModifiersCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("text-lg/7 text-lg/8", "text-lg/8")]
#[case::_1("text-lg/none leading-9", "text-lg/none leading-9")]
#[case::_2("leading-9 text-lg/none", "text-lg/none")]
#[case::_3("w-full w-1/2", "w-1/2")]
fn testItHandlesConflictsAcrossPostfixModifiersCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("foo-1/2 foo-2/3", "foo-2/3")]
#[case::_1("bar-1 bar-2", "bar-2")]
#[case::_2("bar-1 baz-1", "bar-1 baz-1")]
#[case::_3("bar-1/2 bar-2", "bar-2")]
#[case::_4("bar-2 bar-1/2", "bar-1/2")]
#[case::_5("bar-1 baz-1/2", "baz-1/2")]
fn testItHandlesConflictsAcrossPostfixModifiersWithCustomConfigurationCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    let instance = TailwindMerge::new(
        config(&json!({
            "theme": [],
            "classGroups": {
                "foo": ["foo-1/2", "foo-2/3"],
                "bar": ["bar-1", "bar-2"],
                "baz": ["baz-1", "baz-2"],
            },
            "conflictingClassGroups": [],
            "conflictingClassGroupModifiers": {
                "baz": ["bar"],
            },
        })),
        None,
    );

    assert_eq!(output, instance.merge_strs(&[input]).unwrap());
}

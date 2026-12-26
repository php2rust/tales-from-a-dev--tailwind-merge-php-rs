//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/TailwindMergeTest.php

use php2rs_compatibility_tools::value::object::{StdClass, StringableObject};
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_tales_from_a_dev_tailwind_merge_php::{Error, TailwindMerge, TailwindMergeInterface};
use rstest::rstest;
use serde_json::json;

use crate::support::{config, list, merge};

#[rstest]
#[case::_0("mix-blend-normal mix-blend-multiply", "mix-blend-multiply")]
#[case::_1("h-10 h-min", "h-min")]
#[case::_2("stroke-black stroke-1", "stroke-black stroke-1")]
#[case::_3("stroke-2 stroke-[3]", "stroke-[3]")]
#[case::_4("outline-black outline-1", "outline-black outline-1")]
#[case::_5("grayscale-0 grayscale-[50%]", "grayscale-[50%]")]
#[case::_6("grow grow-[2]", "grow-[2]")]
#[case::_7("h-10 lg:h-12 lg:h-20", "h-10 lg:h-20")]
#[case::_8(
    "text-black dark:text-white dark:text-gray-700",
    "text-black dark:text-gray-700"
)]
fn testItHandleBasicMergesCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("", "")]
#[case::_1(
    "my-modifier:fooKey-bar my-modifier:fooKey-baz",
    "my-modifier:fooKey-baz"
)]
#[case::_2(
    "other-modifier:fooKey-bar other-modifier:fooKey-baz",
    "other-modifier:fooKey-baz"
)]
#[case::_3("group fooKey-bar", "fooKey-bar")]
#[case::_4("fooKey-bar group", "group")]
#[case::_5("group other-2", "group other-2")]
#[case::_6("other-2 group", "group")]
fn testItHandleBasicMergesWithConfigCorrectly(#[case] input: &str, #[case] output: &str) {
    let instance = TailwindMerge::new(
        config(&json!({
            "theme": [],
            "classGroups": {
                "fooKey": [{"fooKey": ["bar", "baz"]}],
                "fooKey2": [{"fooKey": ["qux", "quux"]}, "other-2"],
                "otherKey": ["nother", "group"],
            },
            "conflictingClassGroups": {
                "fooKey": ["otherKey"],
                "otherKey": ["fooKey", "fooKey2"],
            },
        })),
        None,
    );

    assert_eq!(output, instance.merge_strs(&[input]).unwrap());
}

#[test]
fn testItHandleBasicMergesWithMultipleParametersCorrectly() {
    let mut inner = PhpArray::new();
    inner.push(list(&["grow-[2]"])).unwrap();
    let mut second = PhpArray::new();
    second.push(Value::Null).unwrap();
    second.push(Value::Bool(false)).unwrap();
    second.push(Value::Array(inner)).unwrap();

    assert_eq!(
        "grow-[2]",
        TailwindMerge::default()
            .merge(&[Value::from("grow"), Value::Array(second)])
            .unwrap()
    );
}

#[test]
fn testItHandlesMultibyteArbitraryValuesWithAPostfix() {
    assert_eq!(
        "text-[length:var(--größe)]/7",
        merge("text-[length:var(--größe)]/[3] text-[length:var(--größe)]/7"),
    );
    assert_eq!(
        "hover:[content:'日本:/'] p-2",
        merge("hover:[content:'日本:/'] p-1 p-2"),
    );
}

#[test]
fn testItGivesTheSameResultOnRepeatedMerges() {
    let instance = TailwindMerge::new(config(&json!({"cacheSize": 0})), None);

    for _iteration in 1..=3 {
        assert_eq!(
            "hover:p-4 p-3 [color:red]",
            instance
                .merge_strs(&["p-2 hover:p-2 hover:p-4 p-3 [color:blue] [color:red]"])
                .unwrap()
        );
    }
}

#[test]
fn testDefaultInstancesAreUnaffectedByCustomConfigurations() {
    let default = TailwindMerge::default();
    assert_eq!(
        "tw:p-2 p-4",
        default.merge_strs(&["tw:p-2 p-2 p-4"]).unwrap()
    );

    let prefixed = TailwindMerge::new(config(&json!({"prefix": "tw"})), None);
    assert_eq!(
        "p-2 tw:p-4",
        prefixed.merge_strs(&["tw:p-2 p-2 tw:p-4"]).unwrap()
    );

    assert_eq!(
        "tw:p-2 p-4",
        default.merge_strs(&["tw:p-2 p-2 p-4"]).unwrap()
    );
    assert_eq!("tw:p-2 p-4", merge("tw:p-2 p-2 p-4"));
}

#[test]
fn testItConvertsStringableArguments() {
    let stringable = StringableObject::object("class@anonymous", "p-4");
    let mut second = PhpArray::new();
    second.push(stringable).unwrap();

    assert_eq!(
        "p-4",
        TailwindMerge::default()
            .merge(&[Value::from("p-2"), Value::Array(second)])
            .unwrap()
    );
}

#[test]
fn testItRejectsArgumentsThatAreNotStrings() {
    let mut second = PhpArray::new();
    second.push(StdClass::object(PhpArray::new())).unwrap();

    let error = TailwindMerge::default()
        .merge(&[Value::from("p-2"), Value::Array(second)])
        .unwrap_err();

    assert!(matches!(error, Error::Type(_)), "{error:?}");
    assert_eq!(
        "Class lists must be strings or arrays of strings, stdClass given.",
        error.to_string()
    );
}

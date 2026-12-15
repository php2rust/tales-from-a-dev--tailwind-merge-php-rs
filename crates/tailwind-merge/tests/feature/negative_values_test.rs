//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/NegativeValuesTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("-m-2 -m-5", "-m-5")]
#[case::_1("-top-12 -top-2000", "-top-2000")]
fn testItHandlesNegativeValuesConflictsCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("-m-2 m-auto", "m-auto")]
#[case::_1("top-12 -top-69", "-top-69")]
fn testItHandlesPositiveAndNegativeValuesCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("-right-1 inset-x-1", "inset-x-1")]
#[case::_1("hover:focus:-right-1 focus:hover:inset-x-1", "focus:hover:inset-x-1")]
fn testItHandlesNegativeGroupValuesCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

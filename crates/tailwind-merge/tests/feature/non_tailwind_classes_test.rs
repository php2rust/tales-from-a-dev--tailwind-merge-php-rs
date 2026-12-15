//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/NonTailwindClassesTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("non-tailwind-class inline block", "non-tailwind-class block")]
#[case::_1("inline block inline-1", "block inline-1")]
#[case::_2("inline block i-inline", "block i-inline")]
#[case::_3(
    "focus:inline focus:block focus:inline-1",
    "focus:block focus:inline-1"
)]
fn testItDoesNotAlterNonTailwindClassesCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

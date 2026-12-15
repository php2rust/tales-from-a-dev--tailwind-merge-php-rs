//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/StandaloneClassesTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("inline block", "block")]
#[case::_1("hover:block hover:inline", "hover:inline")]
#[case::_2("hover:block hover:block", "hover:block")]
#[case::_3(
    "inline hover:inline focus:inline hover:block hover:focus:block",
    "inline focus:inline hover:block hover:focus:block"
)]
#[case::_4("underline line-through", "line-through")]
#[case::_5("line-through no-underline", "no-underline")]
fn testItHandlesStandaloneClassesCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

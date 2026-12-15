//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/PerSideBorderColorsTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("border-t-some-blue border-t-other-blue", "border-t-other-blue")]
#[case::_1("border-t-some-blue border-some-blue", "border-some-blue")]
#[case::_2(
    "border-some-blue border-s-some-blue",
    "border-some-blue border-s-some-blue"
)]
#[case::_3("border-e-some-blue border-some-blue", "border-some-blue")]
fn testItMergesClassesWithPerSideBorderColorsCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

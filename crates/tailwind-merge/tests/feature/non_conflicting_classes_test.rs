//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/NonConflictingClassesTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("border-t border-white/10", "border-t border-white/10")]
#[case::_1("border-t border-white", "border-t border-white")]
#[case::_2("text-3.5xl text-black", "text-3.5xl text-black")]
fn testItMergesNonConflictingClassesCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

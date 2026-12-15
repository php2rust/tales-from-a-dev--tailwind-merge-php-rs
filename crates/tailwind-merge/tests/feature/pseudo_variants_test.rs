//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/PseudoVariantsTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("empty:p-2 empty:p-3", "empty:p-3")]
#[case::_1("hover:empty:p-2 hover:empty:p-3", "hover:empty:p-3")]
#[case::_2("read-only:p-2 read-only:p-3", "read-only:p-3")]
fn testItHandlesPseudoVariantsConflictCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("group-empty:p-2 group-empty:p-3", "group-empty:p-3")]
#[case::_1("peer-empty:p-2 peer-empty:p-3", "peer-empty:p-3")]
#[case::_2("group-empty:p-2 peer-empty:p-3", "group-empty:p-2 peer-empty:p-3")]
#[case::_3("hover:group-empty:p-2 hover:group-empty:p-3", "hover:group-empty:p-3")]
#[case::_4("group-read-only:p-2 group-read-only:p-3", "group-read-only:p-3")]
fn testItHandlesPseudoVariantGroupConflictsProviderCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

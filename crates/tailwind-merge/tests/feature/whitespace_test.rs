//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/WhitespaceTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("p-2 p-4", "p-4")]
#[case::_1("p-2  p-4", "p-4")]
#[case::_2("  p-2 p-4  ", "p-4")]
#[case::_3("p-2\np-4", "p-4")]
#[case::_4("p-2\tp-4", "p-4")]
#[case::_5("p-2\r\np-4", "p-4")]
#[case::_6("flex\n    p-2\n    md:p-4\n    p-6", "flex md:p-4 p-6")]
#[case::_7("", "")]
#[case::_8("   ", "")]
#[case::_9("\n\t ", "")]
#[case::_10("p-4", "p-4")]
fn testItTreatsEveryWhitespaceRunAsASeparator(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[test]
fn testItPreservesSingleSpacesBetweenKeptClasses() {
    assert_eq!(
        "flex items-center gap-2",
        merge("flex\n  items-center\n  gap-2")
    );
}

//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/ClassGroupConflictsTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("overflow-x-auto overflow-x-hidden", "overflow-x-hidden")]
#[case::_1("w-full w-fit", "w-fit")]
#[case::_2(
    "overflow-x-auto overflow-x-hidden overflow-x-scroll",
    "overflow-x-scroll"
)]
#[case::_3(
    "overflow-x-auto hover:overflow-x-hidden overflow-x-scroll",
    "hover:overflow-x-hidden overflow-x-scroll"
)]
#[case::_4(
    "overflow-x-auto hover:overflow-x-hidden hover:overflow-x-auto overflow-x-scroll",
    "hover:overflow-x-auto overflow-x-scroll"
)]
#[case::_5("col-span-1 col-span-full", "col-span-full")]
#[case::_6("columns-12 columns-auto", "columns-auto")]
#[case::_7("columns-auto columns-2xl", "columns-2xl")]
#[case::_8("gap-2 gap-px basis-px basis-3", "gap-px basis-3")]
fn testItMergesClassesFromSameGroupCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("max-w-lg max-w-none", "max-w-none")]
#[case::_1("max-w-none max-w-lg", "max-w-lg")]
#[case::_2("max-h-96 max-h-none", "max-h-none")]
#[case::_3("max-h-none max-h-96", "max-h-96")]
#[case::_4("max-h-[300px] max-h-none", "max-h-none")]
#[case::_5("max-h-none max-h-screen", "max-h-screen")]
fn testItMergesNoneValuesInSizingGroupsCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0(
    "lining-nums tabular-nums diagonal-fractions",
    "lining-nums tabular-nums diagonal-fractions"
)]
#[case::_1(
    "normal-nums tabular-nums diagonal-fractions",
    "tabular-nums diagonal-fractions"
)]
#[case::_2("tabular-nums diagonal-fractions normal-nums", "normal-nums")]
#[case::_3("tabular-nums proportional-nums", "proportional-nums")]
fn testItMergesClassesFromFontVariantNumericSectionCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

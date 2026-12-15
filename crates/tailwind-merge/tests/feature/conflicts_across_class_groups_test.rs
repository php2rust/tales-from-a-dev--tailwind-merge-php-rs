//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/ConflictsAcrossClassGroupsTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("inset-1 inset-x-1", "inset-1 inset-x-1")]
#[case::_1("inset-x-1 inset-1", "inset-1")]
#[case::_2("inset-x-1 left-1 inset-1", "inset-1")]
#[case::_3("inset-x-1 inset-1 left-1", "inset-1 left-1")]
#[case::_4("inset-x-1 right-1 inset-1", "inset-1")]
#[case::_5("inset-x-1 right-1 inset-x-1", "inset-x-1")]
#[case::_6("inset-x-1 right-1 inset-y-1", "inset-x-1 right-1 inset-y-1")]
#[case::_7("right-1 inset-x-1 inset-y-1", "inset-x-1 inset-y-1")]
#[case::_8("inset-x-1 hover:left-1 inset-1", "hover:left-1 inset-1")]
#[case::_9("pl-4 px-6", "px-6")]
fn testItHandlesConflictsAcrossClassGroupsCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("ps-2 px-4", "px-4")]
#[case::_1("pe-2 px-4", "px-4")]
#[case::_2("px-4 ps-2", "px-4 ps-2")]
#[case::_3("pbs-2 py-4", "py-4")]
#[case::_4("ms-2 mx-4", "mx-4")]
#[case::_5("mbe-2 my-4", "my-4")]
#[case::_6("start-2 inset-x-4", "inset-x-4")]
#[case::_7("end-2 inset-x-4", "inset-x-4")]
#[case::_8("inset-bs-2 inset-y-4", "inset-y-4")]
#[case::_9("border-s-2 border-x-4", "border-x-4")]
#[case::_10("border-be-2 border-y-4", "border-y-4")]
#[case::_11("border-s-red-500 border-x-blue-500", "border-x-blue-500")]
#[case::_12("border-bs-red-500 border-y-blue-500", "border-y-blue-500")]
#[case::_13("scroll-ms-2 scroll-mx-4", "scroll-mx-4")]
#[case::_14("scroll-mbs-2 scroll-my-4", "scroll-my-4")]
#[case::_15("scroll-ps-2 scroll-px-4", "scroll-px-4")]
#[case::_16("scroll-pbe-2 scroll-py-4", "scroll-py-4")]
fn testAxisShorthandsOverrideLogicalSidesCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("ring shadow", "ring shadow")]
#[case::_1("ring-2 shadow-md", "ring-2 shadow-md")]
#[case::_2("shadow ring", "shadow ring")]
#[case::_3("shadow-md ring-2", "shadow-md ring-2")]
fn testRingAndShadowClassesDoNotCreateConflictCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("touch-pan-x touch-pan-right", "touch-pan-right")]
#[case::_1("touch-none touch-pan-x", "touch-pan-x")]
#[case::_2("touch-pan-x touch-none", "touch-none")]
#[case::_3(
    "touch-pan-x touch-pan-y touch-pinch-zoom",
    "touch-pan-x touch-pan-y touch-pinch-zoom"
)]
#[case::_4(
    "touch-manipulation touch-pan-x touch-pan-y touch-pinch-zoom",
    "touch-pan-x touch-pan-y touch-pinch-zoom"
)]
#[case::_5("touch-pan-x touch-pan-y touch-pinch-zoom touch-auto", "touch-auto")]
fn testTouchClassesDoCreateConflictsCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("overflow-auto inline line-clamp-1", "line-clamp-1")]
#[case::_1(
    "line-clamp-1 overflow-auto inline",
    "line-clamp-1 overflow-auto inline"
)]
fn testLineClampClassesDoCreateConflictsCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

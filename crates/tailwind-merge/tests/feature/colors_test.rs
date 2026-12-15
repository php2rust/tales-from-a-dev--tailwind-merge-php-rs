//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/ColorsTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("bg-grey-5 bg-hotpink", "bg-hotpink")]
#[case::_1("hover:bg-grey-5 hover:bg-hotpink", "hover:bg-hotpink")]
#[case::_2(
    "stroke-[hsl(350_80%_0%)] stroke-[10px]",
    "stroke-[hsl(350_80%_0%)] stroke-[10px]"
)]
fn testItHandlesColorConflictsCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0(
    "text-sm text-[color(display-p3_1_0_0/50%)]",
    "text-sm text-[color(display-p3_1_0_0/50%)]"
)]
#[case::_1(
    "text-[color(display-p3_1_0_0/50%)] text-sm",
    "text-[color(display-p3_1_0_0/50%)] text-sm"
)]
#[case::_2(
    "text-red-500 text-[color(display-p3_1_0_0/50%)]",
    "text-[color(display-p3_1_0_0/50%)]"
)]
#[case::_3("text-[color(display-p3_1_0_0/50%)] text-red-500", "text-red-500")]
#[case::_4(
    "border-2 border-[color(display-p3_1_0_0/50%)]",
    "border-2 border-[color(display-p3_1_0_0/50%)]"
)]
#[case::_5(
    "border-[color(display-p3_1_0_0/50%)] border-2",
    "border-[color(display-p3_1_0_0/50%)] border-2"
)]
#[case::_6(
    "stroke-2 stroke-[color(display-p3_1_0_0/50%)]",
    "stroke-2 stroke-[color(display-p3_1_0_0/50%)]"
)]
#[case::_7(
    "stroke-[color(display-p3_1_0_0/50%)] stroke-2",
    "stroke-[color(display-p3_1_0_0/50%)] stroke-2"
)]
#[case::_8(
    "text-sm text-[light-dark(white,rgb(0_0_0/50%))]",
    "text-sm text-[light-dark(white,rgb(0_0_0/50%))]"
)]
#[case::_9(
    "text-[light-dark(white,rgb(0_0_0/50%))] text-sm",
    "text-[light-dark(white,rgb(0_0_0/50%))] text-sm"
)]
#[case::_10(
    "text-red-500 text-[light-dark(white,rgb(0_0_0/50%))]",
    "text-[light-dark(white,rgb(0_0_0/50%))]"
)]
#[case::_11("text-[light-dark(white,rgb(0_0_0/50%))] text-red-500", "text-red-500")]
#[case::_12(
    "border-2 border-[light-dark(white,rgb(0_0_0/50%))]",
    "border-2 border-[light-dark(white,rgb(0_0_0/50%))]"
)]
#[case::_13(
    "border-[light-dark(white,rgb(0_0_0/50%))] border-2",
    "border-[light-dark(white,rgb(0_0_0/50%))] border-2"
)]
#[case::_14(
    "stroke-2 stroke-[light-dark(white,rgb(0_0_0/50%))]",
    "stroke-2 stroke-[light-dark(white,rgb(0_0_0/50%))]"
)]
#[case::_15(
    "stroke-[light-dark(white,rgb(0_0_0/50%))] stroke-2",
    "stroke-[light-dark(white,rgb(0_0_0/50%))] stroke-2"
)]
fn testItHandlesColorFunctionsWithPercentagesCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

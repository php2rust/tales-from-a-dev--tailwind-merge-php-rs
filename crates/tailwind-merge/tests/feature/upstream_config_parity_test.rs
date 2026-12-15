//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/UpstreamConfigParityTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("outline outline-2", "outline-2")]
#[case::_1("outline-2 outline", "outline")]
#[case::_2("outline outline-red-500", "outline outline-red-500")]
#[case::_3("outline-(--x) outline-red-500", "outline-red-500")]
#[case::_4("outline-(length:--x) outline-2", "outline-2")]
#[case::_5("diagonal-fractions stacked-fractions", "stacked-fractions")]
#[case::_6("backdrop-invert backdrop-invert-0", "backdrop-invert-0")]
#[case::_7(
    "perspective-origin-left-top perspective-origin-center",
    "perspective-origin-center"
)]
#[case::_8("delay-initial delay-100", "delay-initial delay-100")]
#[case::_9("skew-px skew-2", "skew-px skew-2")]
#[case::_10("skew-x-px skew-x-2", "skew-x-px skew-x-2")]
#[case::_11(
    "inset-shadow-(--x) inset-shadow-red-500",
    "inset-shadow-(--x) inset-shadow-red-500"
)]
#[case::_12("inset-shadow-(shadow:--x) inset-shadow-sm", "inset-shadow-sm")]
#[case::_13("text-shadow-sm text-shadow-lg", "text-shadow-lg")]
#[case::_14("opacity-(--x) opacity-50", "opacity-50")]
#[case::_15("mask-radial-(--x) mask-radial-[circle]", "mask-radial-[circle]")]
#[case::_16("mask-conic-45 mask-conic-90", "mask-conic-90")]
#[case::_17(
    "mask-linear-from-(--x) mask-linear-from-red-500",
    "mask-linear-from-red-500"
)]
#[case::_18(
    "mask-linear-from-(position:--x) mask-linear-from-10",
    "mask-linear-from-10"
)]
fn testItMatchesTailwindMerge(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

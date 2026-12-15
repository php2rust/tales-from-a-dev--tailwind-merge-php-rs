//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/GrammarAdditionsTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("contain-layout contain-paint", "contain-layout contain-paint")]
#[case::_1(
    "contain-layout contain-paint contain-style contain-size",
    "contain-layout contain-paint contain-style contain-size"
)]
#[case::_2("contain-size contain-inline-size", "contain-inline-size")]
#[case::_3("contain-layout contain-paint contain-none", "contain-none")]
#[case::_4("contain-strict contain-content", "contain-content")]
#[case::_5("contain-none contain-paint", "contain-paint")]
#[case::_6("contain-[size_layout] contain-none", "contain-none")]
#[case::_7("contain-(--my-contain) contain-strict", "contain-strict")]
#[case::_8("hover:contain-none contain-paint", "hover:contain-none contain-paint")]
#[case::_9(
    "object-contain contain-none bg-contain overscroll-contain",
    "object-contain contain-none bg-contain overscroll-contain"
)]
#[case::_10("bg-gradient-to-r bg-gradient-to-l", "bg-gradient-to-l")]
#[case::_11("bg-gradient-to-r bg-linear-to-l", "bg-linear-to-l")]
#[case::_12("bg-none bg-gradient-to-tr", "bg-gradient-to-tr")]
#[case::_13("bg-gradient-to-r bg-red-500", "bg-gradient-to-r bg-red-500")]
#[case::_14("auto-cols-4 auto-cols-min", "auto-cols-min")]
#[case::_15("auto-cols-fr auto-cols-12", "auto-cols-12")]
#[case::_16("auto-rows-px auto-rows-2.5", "auto-rows-2.5")]
#[case::_17("auto-cols-4 auto-rows-4", "auto-cols-4 auto-rows-4")]
fn testItHandlesGrammarAdditionsCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

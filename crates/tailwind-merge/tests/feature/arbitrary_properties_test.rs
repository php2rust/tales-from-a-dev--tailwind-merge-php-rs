//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/ArbitraryPropertiesTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("[paint-order:markers] [paint-order:normal]", "[paint-order:normal]")]
#[case::_1(
    "[paint-order:markers] [--my-var:2rem] [paint-order:normal] [--my-var:4px]",
    "[paint-order:normal] [--my-var:4px]"
)]
fn testHandlesArbitraryPropertyConflictsCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0(
    "[paint-order:markers] hover:[paint-order:normal]",
    "[paint-order:markers] hover:[paint-order:normal]"
)]
#[case::_1(
    "hover:[paint-order:markers] hover:[paint-order:normal]",
    "hover:[paint-order:normal]"
)]
#[case::_2(
    "hover:focus:[paint-order:markers] focus:hover:[paint-order:normal]",
    "focus:hover:[paint-order:normal]"
)]
#[case::_3(
    "[paint-order:markers] [paint-order:normal] [--my-var:2rem] lg:[--my-var:4px]",
    "[paint-order:normal] [--my-var:2rem] lg:[--my-var:4px]"
)]
#[case::_4(
    "bg-[#B91C1C] bg-radial-[at_50%_75%] bg-radial-[at_25%_25%]",
    "bg-[#B91C1C] bg-radial-[at_25%_25%]"
)]
fn testHandlesArbitraryPropertyConflictsModifiersCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0(
    "[-unknown-prop:::123:::] [-unknown-prop:url(https://hi.com)]",
    "[-unknown-prop:url(https://hi.com)]"
)]
fn testHandlesComplexArbitraryPropertyConflictsCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("![some:prop] [some:other]", "![some:prop] [some:other]")]
#[case::_1(
    "![some:prop] [some:other] [some:one] ![some:another]",
    "[some:one] ![some:another]"
)]
fn testHandlesImportantModifierCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/ImportantModifierTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("font-medium! font-bold!", "font-bold!")]
#[case::_1("font-medium! font-bold! font-thin", "font-bold! font-thin")]
#[case::_2("right-2! -inset-x-px!", "-inset-x-px!")]
#[case::_3("focus:inline! focus:block!", "focus:block!")]
#[case::_4("[--my-var:20px]! [--my-var:30px]!", "[--my-var:30px]!")]
#[case::_5("!font-medium !font-bold", "!font-bold")]
#[case::_6("!font-medium !font-bold font-thin", "!font-bold font-thin")]
#[case::_7("!right-2 !-inset-x-px", "!-inset-x-px")]
#[case::_8("focus:!inline focus:!block", "focus:!block")]
#[case::_9("![--my-var:20px] ![--my-var:30px]", "![--my-var:30px]")]
#[case::_10("!leading-3 !text-lg/7", "!text-lg/7")]
#[case::_11("leading-3! text-lg/7!", "text-lg/7!")]
#[case::_12("hover:!leading-3 hover:!text-lg/7", "hover:!text-lg/7")]
#[case::_13("!text-lg/7 !text-lg/9", "!text-lg/9")]
fn testItHandlesImportantModifierCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryValueSizeValidatorTest.php

use rstest::rstest;
use tailwind_merge::validators::{ArbitraryValueSizeValidator, ValidatorInterface};

#[rstest]
#[case::_0("[size:2px]", true)]
#[case::_1("[size:bla]", true)]
#[case::_2("[length:bla]", true)]
#[case::_3("[2px]", false)]
#[case::_4("[bla]", false)]
#[case::_5("size:2px", false)]
#[case::_6("[percentage:bla]", false)]
fn testIsArbitrarySize(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryValueSizeValidator::validate(value));
}

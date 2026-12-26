//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryValueNumberValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryValueNumberValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("[number:black]", true)]
#[case::_1("[number:bla]", true)]
#[case::_2("[number:230]", true)]
#[case::_3("[450]", true)]
#[case::_4("[2px]", false)]
#[case::_5("[bla]", false)]
#[case::_6("[black]", false)]
#[case::_7("black", false)]
#[case::_8("450", false)]
fn testIsArbitraryNumber(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryValueNumberValidator::validate(value));
}

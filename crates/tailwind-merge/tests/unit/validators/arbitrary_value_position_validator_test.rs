//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryValuePositionValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryValuePositionValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("[position:2px]", true)]
#[case::_1("[position:bla]", true)]
#[case::_2("[percentage:bla]", true)]
#[case::_3("[2px]", false)]
#[case::_4("[bla]", false)]
#[case::_5("position:2px", false)]
fn testIsArbitraryPosition(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryValuePositionValidator::validate(value));
}

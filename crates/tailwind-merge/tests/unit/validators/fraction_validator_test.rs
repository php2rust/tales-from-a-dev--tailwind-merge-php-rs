//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/FractionValidatorTest.php

use rstest::rstest;
use tailwind_merge::validators::{FractionValidator, ValidatorInterface};

#[rstest]
#[case::_0("1/2", true)]
#[case::_1("123/209", true)]
#[case::_2("1", false)]
#[case::_3("1/2/3", false)]
#[case::_4("[1/2]", false)]
fn testIsInteger(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, FractionValidator::validate(value));
}

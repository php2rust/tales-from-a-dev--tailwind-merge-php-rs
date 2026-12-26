//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/FractionValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    FractionValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("1/2", true)]
#[case::_1("123/209", true)]
#[case::_2("1", false)]
#[case::_3("1/2/3", false)]
#[case::_4("[1/2]", false)]
fn testIsInteger(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, FractionValidator::validate(value));
}

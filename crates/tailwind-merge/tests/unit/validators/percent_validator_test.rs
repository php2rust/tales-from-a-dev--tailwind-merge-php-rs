//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/PercentValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    PercentValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("1%", true)]
#[case::_1("100.001%", true)]
#[case::_2(".01%", true)]
#[case::_3("0%", true)]
#[case::_4("0", false)]
#[case::_5("one%", false)]
fn testIsPercent(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, PercentValidator::validate(value));
}

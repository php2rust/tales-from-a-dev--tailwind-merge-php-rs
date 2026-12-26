//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/NumberValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{NumberValidator, ValidatorInterface};
use rstest::rstest;

#[rstest]
#[case::_0("1", true)]
#[case::_1("123", true)]
#[case::_2("8312", true)]
#[case::_3("8312.2", true)]
#[case::_4("1.2", true)]
#[case::_5("[8312]", false)]
#[case::_6("[2]", false)]
#[case::_7("[8312px]", false)]
#[case::_8("[8312%]", false)]
#[case::_9("[8312rem]", false)]
#[case::_10("one", false)]
#[case::_11("1/2", false)]
#[case::_12("1%", false)]
#[case::_13("1px", false)]
fn testIsNumber(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, NumberValidator::validate(value));
}

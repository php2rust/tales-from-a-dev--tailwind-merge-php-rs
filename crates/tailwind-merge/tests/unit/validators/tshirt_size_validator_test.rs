//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/TshirtSizeValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    TshirtSizeValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("xs", true)]
#[case::_1("sm", true)]
#[case::_2("md", true)]
#[case::_3("lg", true)]
#[case::_4("xl", true)]
#[case::_5("2xl", true)]
#[case::_6("2.5xl", true)]
#[case::_7("10xl", true)]
#[case::_8("2xs", true)]
#[case::_9("2lg", true)]
#[case::_10("", false)]
#[case::_11("hello", false)]
#[case::_12("1", false)]
#[case::_13("xl3", false)]
#[case::_14("2xl3", false)]
#[case::_15("-xl", false)]
#[case::_16("[sm]", false)]
fn testIsTshirtSize(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, TshirtSizeValidator::validate(value));
}

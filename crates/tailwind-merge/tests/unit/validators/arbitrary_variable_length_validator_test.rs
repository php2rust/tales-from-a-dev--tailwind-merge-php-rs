//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryVariableLengthValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryVariableLengthValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("(length:test)", true)]
#[case::_1("(other:test)", false)]
#[case::_2("(test)", false)]
#[case::_3("length:test", false)]
fn testIsArbitraryVariableLength(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryVariableLengthValidator::validate(value));
}

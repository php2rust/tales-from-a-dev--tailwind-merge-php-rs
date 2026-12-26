//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryVariableSizeValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryVariableSizeValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("(size:test)", true)]
#[case::_1("(length:test)", true)]
#[case::_2("(other:test)", false)]
#[case::_3("(test)", false)]
#[case::_4("size:test", false)]
#[case::_5("(percentage:test)", false)]
fn testIsArbitraryVariableSize(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryVariableSizeValidator::validate(value));
}

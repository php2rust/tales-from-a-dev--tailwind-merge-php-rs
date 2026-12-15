//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryVariableSizeValidatorTest.php

use rstest::rstest;
use tailwind_merge::validators::{ArbitraryVariableSizeValidator, ValidatorInterface};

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

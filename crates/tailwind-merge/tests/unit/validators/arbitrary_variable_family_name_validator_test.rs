//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryVariableFamilyNameValidatorTest.php

use rstest::rstest;
use tailwind_merge::validators::{ArbitraryVariableFamilyNameValidator, ValidatorInterface};

#[rstest]
#[case::_0("(family-name:test)", true)]
#[case::_1("(other:test)", false)]
#[case::_2("(test)", false)]
#[case::_3("family-name:test", false)]
fn testIsArbitraryVariableFamilyName(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(
        expected,
        ArbitraryVariableFamilyNameValidator::validate(value)
    );
}

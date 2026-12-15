//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryVariableShadowValidatorTest.php

use rstest::rstest;
use tailwind_merge::validators::{ArbitraryVariableShadowValidator, ValidatorInterface};

#[rstest]
#[case::_0("(shadow:test)", true)]
#[case::_1("(test)", true)]
#[case::_2("(other:test)", false)]
#[case::_3("shadow:test", false)]
fn testIsArbitraryVariableShadow(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryVariableShadowValidator::validate(value));
}

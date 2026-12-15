//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryVariableWeightValidatorTest.php

use rstest::rstest;
use tailwind_merge::validators::{ArbitraryVariableWeightValidator, ValidatorInterface};

#[rstest]
#[case::_0("(weight:test)", true)]
#[case::_1("(number:test)", true)]
#[case::_2("(--my-weight)", true)]
#[case::_3("(other:test)", false)]
#[case::_4("weight:test", false)]
#[case::_5("[weight:test]", false)]
#[case::_6("(0:test)", false)]
fn testIsArbitraryVariableWeight(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryVariableWeightValidator::validate(value));
}

//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryVariableWeightValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryVariableWeightValidator, ValidatorInterface,
};
use rstest::rstest;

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

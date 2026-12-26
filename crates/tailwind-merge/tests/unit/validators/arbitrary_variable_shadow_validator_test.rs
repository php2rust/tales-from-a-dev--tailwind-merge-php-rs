//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryVariableShadowValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryVariableShadowValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("(shadow:test)", true)]
#[case::_1("(test)", true)]
#[case::_2("(other:test)", false)]
#[case::_3("shadow:test", false)]
fn testIsArbitraryVariableShadow(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryVariableShadowValidator::validate(value));
}

//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryVariableFamilyNameValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryVariableFamilyNameValidator, ValidatorInterface,
};
use rstest::rstest;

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

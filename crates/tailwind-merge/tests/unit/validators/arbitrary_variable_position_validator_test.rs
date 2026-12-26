//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryVariablePositionValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryVariablePositionValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("(position:test)", true)]
#[case::_1("(other:test)", false)]
#[case::_2("(test)", false)]
#[case::_3("position:test", false)]
#[case::_4("percentage:test", false)]
fn testIsArbitraryVariablePosition(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(
        expected,
        ArbitraryVariablePositionValidator::validate(value)
    );
}

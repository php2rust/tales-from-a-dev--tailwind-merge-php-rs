//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryVariableImageValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryVariableImageValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("(image:test)", true)]
#[case::_1("(url:test)", true)]
#[case::_2("(other:test)", false)]
#[case::_3("(test)", false)]
#[case::_4("image:test", false)]
fn testIsArbitraryVariableImage(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryVariableImageValidator::validate(value));
}

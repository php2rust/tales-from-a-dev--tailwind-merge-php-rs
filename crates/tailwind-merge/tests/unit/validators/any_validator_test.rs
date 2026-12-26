//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/AnyValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{AnyValidator, ValidatorInterface};
use rstest::rstest;

#[rstest]
#[case::_0("", true)]
#[case::_1("something", true)]
fn testIsAnyValue(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, AnyValidator::validate(value));
}

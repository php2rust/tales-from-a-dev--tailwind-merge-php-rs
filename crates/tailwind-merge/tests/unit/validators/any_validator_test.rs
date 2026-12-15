//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/AnyValidatorTest.php

use rstest::rstest;
use tailwind_merge::validators::{AnyValidator, ValidatorInterface};

#[rstest]
#[case::_0("", true)]
#[case::_1("something", true)]
fn testIsAnyValue(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, AnyValidator::validate(value));
}

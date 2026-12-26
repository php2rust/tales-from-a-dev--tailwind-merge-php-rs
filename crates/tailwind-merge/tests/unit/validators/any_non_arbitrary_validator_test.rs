//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/AnyNonArbitraryValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    AnyNonArbitraryValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("test", true)]
#[case::_1("1234-hello-world", true)]
#[case::_2("[hello", true)]
#[case::_3("hello]", true)]
#[case::_4("[)", true)]
#[case::_5("[hello)", true)]
#[case::_6("[test]", false)]
#[case::_7("[label:test]", false)]
#[case::_8("(test)", false)]
#[case::_9("(label:test)", false)]
fn testIsAnyNonArbitraryValue(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, AnyNonArbitraryValidator::validate(value));
}

//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryValueValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryValueValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("[1]", true)]
#[case::_1("[bla]", true)]
#[case::_2("[not-an-arbitrary-value?]", true)]
#[case::_3("[auto,auto,minmax(0,1fr),calc(100vw-50%)]", true)]
#[case::_4("[]", false)]
#[case::_5("[1", false)]
#[case::_6("1]", false)]
#[case::_7("1", false)]
#[case::_8("one", false)]
#[case::_9("o[n]e", false)]
fn testIsArbitraryValue(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryValueValidator::validate(value));
}

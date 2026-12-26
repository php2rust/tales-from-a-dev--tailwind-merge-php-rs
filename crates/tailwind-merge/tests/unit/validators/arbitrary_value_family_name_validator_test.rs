//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryValueFamilyNameValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryValueFamilyNameValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("[family-name:Open_Sans]", true)]
#[case::_1("[family-name:var(--my-font)]", true)]
#[case::_2("[Open_Sans]", false)]
#[case::_3("[number:400]", false)]
#[case::_4("[weight:400]", false)]
#[case::_5("family-name:test", false)]
#[case::_6("(family-name:test)", false)]
fn testIsArbitraryFamilyName(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryValueFamilyNameValidator::validate(value));
}

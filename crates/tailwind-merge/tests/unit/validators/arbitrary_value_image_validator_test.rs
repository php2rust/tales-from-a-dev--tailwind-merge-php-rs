//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryValueImageValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryValueImageValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("[url:var(--my-url)]", true)]
#[case::_1("[url(something)]", true)]
#[case::_2("[url:bla]", true)]
#[case::_3("[image:bla]", true)]
#[case::_4("[linear-gradient(something)]", true)]
#[case::_5("[repeating-conic-gradient(something)]", true)]
#[case::_6("[var(--my-url)]", false)]
#[case::_7("[bla]", false)]
#[case::_8("url:2px", false)]
#[case::_9("url(2px)", false)]
fn testIsArbitraryImage(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryValueImageValidator::validate(value));
}

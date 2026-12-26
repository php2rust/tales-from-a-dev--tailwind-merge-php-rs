//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryValueShadowValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryValueShadowValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("[0_35px_60px_-15px_rgba(0,0,0,0.3)]", true)]
#[case::_1("[inset_0_1px_0,inset_0_-1px_0]", true)]
#[case::_2("[0_0_#00f]", true)]
#[case::_3("[.5rem_0_rgba(5,5,5,5)]", true)]
#[case::_4("[-.5rem_0_#123456]", true)]
#[case::_5("[0.5rem_-0_#123456]", true)]
#[case::_6("[0.5rem_-0.005vh_#123456]", true)]
#[case::_7("[0.5rem_-0.005vh]", true)]
#[case::_8("[rgba(5,5,5,5)]", false)]
#[case::_9("[#00f]", false)]
#[case::_10("[something-else]", false)]
fn testIsArbitraryShadow(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryValueShadowValidator::validate(value));
}

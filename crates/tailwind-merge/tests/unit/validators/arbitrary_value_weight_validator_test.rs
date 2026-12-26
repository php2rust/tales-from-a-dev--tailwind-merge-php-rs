//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryValueWeightValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryValueWeightValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("[weight:400]", true)]
#[case::_1("[weight:bold]", true)]
#[case::_2("[number:400]", true)]
#[case::_3("[number:var(--my-weight)]", true)]
#[case::_4("[400]", true)]
#[case::_5("[bold]", true)]
#[case::_6("[family-name:test]", false)]
#[case::_7("weight:400", false)]
#[case::_8("(weight:400)", false)]
#[case::_9("[0:red]", false)]
#[case::_10("[0:400]", false)]
fn testIsArbitraryWeight(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryValueWeightValidator::validate(value));
}

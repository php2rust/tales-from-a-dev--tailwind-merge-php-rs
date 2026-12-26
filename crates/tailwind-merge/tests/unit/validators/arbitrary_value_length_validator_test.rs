//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryValueLengthValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryValueLengthValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("[3.7%]", true)]
#[case::_1("[481px]", true)]
#[case::_2("[19.1rem]", true)]
#[case::_3("[50vw]", true)]
#[case::_4("[56vh]", true)]
#[case::_5("[length:var(--arbitrary)]", true)]
#[case::_6("[1cap]", true)]
#[case::_7("[1ic]", true)]
#[case::_8("[1rex]", true)]
#[case::_9("[1rch]", true)]
#[case::_10("[1rcap]", true)]
#[case::_11("[1ric]", true)]
#[case::_12("[1svi]", true)]
#[case::_13("[1lvb]", true)]
#[case::_14("[1dvmin]", true)]
#[case::_15("[1dvmax]", true)]
#[case::_16("[2Q]", true)]
#[case::_17("[--spacing(4)]", true)]
#[case::_18("[calc(--spacing(4)-1px)]", true)]
#[case::_19("[0:2px]", false)]
#[case::_20("1", false)]
#[case::_21("3px", false)]
#[case::_22("1d5", false)]
#[case::_23("[1]", false)]
#[case::_24("[12px", false)]
#[case::_25("12px]", false)]
#[case::_26("one", false)]
#[case::_27("[color(display-p3_1_0_0/50%)]", false)]
#[case::_28("[light-dark(white,rgb(0_0_0/50%))]", false)]
#[case::_29("[--alpha(red/20%)]", false)]
#[case::_30("[2q]", false)]
#[case::_31("[var(--spacing)]", false)]
fn testIsArbitraryLength(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryValueLengthValidator::validate(value));
}

//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/LengthValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{LengthValidator, ValidatorInterface};
use rstest::rstest;

#[rstest]
#[case::_0("1", true)]
#[case::_1("1023713", true)]
#[case::_2("1.5", true)]
#[case::_3("1231.503761", true)]
#[case::_4("px", true)]
#[case::_5("full", true)]
#[case::_6("screen", true)]
#[case::_7("1/2", true)]
#[case::_8("123/345", true)]
#[case::_9("[3.7%]", false)]
#[case::_10("[481px]", false)]
#[case::_11("[19.1rem]", false)]
#[case::_12("[50vw]", false)]
#[case::_13("[56vh]", false)]
#[case::_14("[length:var(--arbitrary)]", false)]
#[case::_15("1d5", false)]
#[case::_16("[1]", false)]
#[case::_17("[12px", false)]
#[case::_18("12px]", false)]
#[case::_19("one", false)]
fn testIsLength(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, LengthValidator::validate(value));
}

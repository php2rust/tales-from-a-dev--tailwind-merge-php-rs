//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/ArbitraryVariableValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    ArbitraryVariableValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("(1)", true)]
#[case::_1("(bla)", true)]
#[case::_2("(not-an-arbitrary-value?)", true)]
#[case::_3("(--my-arbitrary-variable)", true)]
#[case::_4("(label:--my-arbitrary-variable)", true)]
#[case::_5("()", false)]
#[case::_6("(1", false)]
#[case::_7("1)", false)]
#[case::_8("1", false)]
#[case::_9("one", false)]
#[case::_10("o[n]e", false)]
fn testIsArbitraryVariable(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, ArbitraryVariableValidator::validate(value));
}

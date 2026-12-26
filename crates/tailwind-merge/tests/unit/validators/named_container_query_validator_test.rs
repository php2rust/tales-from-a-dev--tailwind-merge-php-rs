//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/Validators/NamedContainerQueryValidatorTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::validators::{
    NamedContainerQueryValidator, ValidatorInterface,
};
use rstest::rstest;

#[rstest]
#[case::_0("@container/sidebar", true)]
#[case::_1("@container/main", true)]
#[case::_2("@container/a", true)]
#[case::_3("@container-size/sidebar", true)]
#[case::_4("@container-size/main", true)]
#[case::_5("@container-normal/sidebar", true)]
#[case::_6("@container-normal/main", true)]
#[case::_7("@container", false)]
#[case::_8("@container-size", false)]
#[case::_9("@container-normal", false)]
#[case::_10("@container/", false)]
#[case::_11("@container-size/", false)]
#[case::_12("@container-normal/", false)]
#[case::_13("container/sidebar", false)]
#[case::_14("@containers/sidebar", false)]
fn testIsNamedContainerQuery(#[case] value: &str, #[case] expected: bool) {
    assert_eq!(expected, NamedContainerQueryValidator::validate(value));
}

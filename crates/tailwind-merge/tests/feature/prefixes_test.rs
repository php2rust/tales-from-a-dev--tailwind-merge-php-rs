//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/PrefixesTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::TailwindMerge;
use rstest::rstest;
use serde_json::json;

use crate::support::config;

#[rstest]
#[case::_0("tw:block tw:hidden", "tw:hidden")]
#[case::_1("block hidden", "block hidden")]
#[case::_2("tw:p-3 tw:p-2", "tw:p-2")]
#[case::_3("p-3 p-2", "p-3 p-2")]
#[case::_4("tw:right-0! tw:inset-0!", "tw:inset-0!")]
#[case::_5(
    "tw:hover:focus:right-0! tw:focus:hover:inset-0!",
    "tw:focus:hover:inset-0!"
)]
fn testItHandlesBasicMergesWithPrefixConfigCorrectly(#[case] input: &str, #[case] output: &str) {
    let merger = TailwindMerge::new(config(&json!({"prefix": "tw"})), None);

    assert_eq!(output, merger.merge_strs(&[input]).unwrap());
}

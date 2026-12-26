//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/CorpusParityTest.php
//!
//! The fixtures are upstream's tests/Fixtures/tailwind-merge/corpus,
//! copied to tests/data/corpus.

use php2rs_tales_from_a_dev_tailwind_merge_php::TailwindMerge;
use rstest::rstest;

use crate::support::read_json;

#[rstest]
#[case::calcom("calcom")]
#[case::dub("dub")]
#[case::shadcn_ui("shadcn-ui")]
fn testItMatchesTailwindMergeOnRealClassLists(#[case] fixture: &str) {
    let cases = read_json(&format!("corpus/{fixture}.json"));
    let cases = cases.as_array().unwrap();
    assert_ne!(0, cases.len());

    // One merger for the whole file, as an application would use it.
    let tailwind_merge = TailwindMerge::default();
    let mut mismatches = Vec::new();

    for (index, case) in cases.iter().enumerate() {
        let input = case[0].as_str().unwrap();
        let expected = case[1].as_str().unwrap();
        let actual = tailwind_merge.merge_strs(&[input]).unwrap();

        if expected != actual {
            mismatches.push(format!(
                "#{index}\n  input:    {input}\n  expected: {expected}\n  actual:   {actual}"
            ));
        }
    }

    assert!(
        mismatches.is_empty(),
        "{} of {} cases differ from tailwind-merge\n{}",
        mismatches.len(),
        cases.len(),
        mismatches.join("\n")
    );
}

//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Unit/ClassListMergerTest.php

use php2rs_tales_from_a_dev_tailwind_merge_php::support::class_list_merger::ClassListMerger;
use php2rs_tales_from_a_dev_tailwind_merge_php::support::config::Config;

const MEMO_LIMIT: usize = 5000;

#[test]
fn testFullMemoIsNotChurnedByAScan() {
    let mut merger = ClassListMerger::new(&Config::get_default_config(), true);

    // More distinct names than the memo holds, but fewer misses than trigger a rotation.
    for i in 0..MEMO_LIMIT + 1000 {
        merger.merge(&format!("p-[{i}px]")).unwrap();
    }

    let resolved_class_cache = merger.resolved_class_cache();
    assert_eq!(MEMO_LIMIT, resolved_class_cache.len());
    assert!(resolved_class_cache.contains_key("p-[0px]"));
    assert!(!resolved_class_cache.contains_key("p-[5500px]"));
}

#[test]
fn testFullMemoRotatesOnceTheWorkingSetHasMoved() {
    let mut merger = ClassListMerger::new(&Config::get_default_config(), true);

    // Fill the memo, then miss as many times again, as a long-running worker does.
    for i in 0..2 * MEMO_LIMIT {
        merger.merge(&format!("p-[{i}px]")).unwrap();
    }

    assert_eq!("p-4", merger.merge("p-2 p-4").unwrap());

    let resolved_class_cache = merger.resolved_class_cache();
    assert!(resolved_class_cache.contains_key("p-2"));
    assert!(resolved_class_cache.contains_key("p-4"));

    // The rotated-out generation still answers.
    assert!(
        merger
            .previous_resolved_class_cache()
            .contains_key("p-[100px]")
    );
    assert_eq!("p-[200px]", merger.merge("p-[100px] p-[200px]").unwrap());
}

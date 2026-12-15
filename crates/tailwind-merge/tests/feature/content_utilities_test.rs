//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/ContentUtilitiesTest.php

use crate::support::merge;

#[test]
fn testItMergesContentUtilitiesCorrectly() {
    assert_eq!(
        "content-[attr(data-content)]",
        merge("content-['hello'] content-[attr(data-content)]")
    );
}

//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/ArbitraryVariantsTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("[p]:underline [p]:line-through", "[p]:line-through")]
#[case::_1("[&>*]:underline [&>*]:line-through", "[&>*]:line-through")]
#[case::_2(
    "[&>*]:underline [&>*]:line-through [&_div]:line-through",
    "[&>*]:line-through [&_div]:line-through"
)]
#[case::_3(
    "supports-[display:grid]:flex supports-[display:grid]:grid",
    "supports-[display:grid]:grid"
)]
fn testItHandlesArbitraryVariantsCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0(
    "dark:lg:hover:[&>*]:underline dark:lg:hover:[&>*]:line-through",
    "dark:lg:hover:[&>*]:line-through"
)]
#[case::_1(
    "dark:lg:hover:[&>*]:underline dark:hover:lg:[&>*]:line-through",
    "dark:hover:lg:[&>*]:line-through"
)]
#[case::_2(
    "hover:[&>*]:underline [&>*]:hover:line-through",
    "hover:[&>*]:underline [&>*]:hover:line-through"
)]
#[case::_3(
    "hover:dark:[&>*]:underline dark:hover:[&>*]:underline dark:[&>*]:hover:line-through",
    "dark:hover:[&>*]:underline dark:[&>*]:hover:line-through"
)]
fn testItHandlesArbitraryVariantsWithModifiersCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0(
    "[@media_screen{@media(hover:hover)}]:underline [@media_screen{@media(hover:hover)}]:line-through",
    "[@media_screen{@media(hover:hover)}]:line-through"
)]
#[case::_1(
    "hover:[@media_screen{@media(hover:hover)}]:underline hover:[@media_screen{@media(hover:hover)}]:line-through",
    "hover:[@media_screen{@media(hover:hover)}]:line-through"
)]
fn testItHandlesArbitraryVariantsWithComplexSyntaxCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0(
    "[&[data-open]]:underline [&[data-open]]:line-through",
    "[&[data-open]]:line-through"
)]
fn testItHandlesArbitraryVariantsWithAttributeSelectorCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0(
    "[&[data-foo][data-bar]:not([data-baz])]:underline [&[data-foo][data-bar]:not([data-baz])]:line-through",
    "[&[data-foo][data-bar]:not([data-baz])]:line-through"
)]
fn testItHandlesArbitraryVariantsWithMultipleAttributeSelectorCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0(
    "[&>*]:[&_div]:underline [&>*]:[&_div]:line-through",
    "[&>*]:[&_div]:line-through"
)]
#[case::_1(
    "[&>*]:[&_div]:underline [&_div]:[&>*]:line-through",
    "[&>*]:[&_div]:underline [&_div]:[&>*]:line-through"
)]
#[case::_2(
    "hover:dark:[&>*]:focus:disabled:[&_div]:underline dark:hover:[&>*]:disabled:focus:[&_div]:line-through",
    "dark:hover:[&>*]:disabled:focus:[&_div]:line-through"
)]
#[case::_3(
    "hover:dark:[&>*]:focus:[&_div]:disabled:underline dark:hover:[&>*]:disabled:focus:[&_div]:line-through",
    "hover:dark:[&>*]:focus:[&_div]:disabled:underline dark:hover:[&>*]:disabled:focus:[&_div]:line-through"
)]
fn testItHandlesMultipleArbitraryVariantsCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("[&>*]:[color:red] [&>*]:[color:blue]", "[&>*]:[color:blue]")]
#[case::_1(
    "[&[data-foo][data-bar]:not([data-baz])]:nod:noa:[color:red] [&[data-foo][data-bar]:not([data-baz])]:noa:nod:[color:blue]",
    "[&[data-foo][data-bar]:not([data-baz])]:noa:nod:[color:blue]"
)]
fn testItHandlesArbitraryVariantsWithArbitraryPropertiesCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

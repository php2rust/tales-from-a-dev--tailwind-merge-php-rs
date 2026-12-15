//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/ArbitraryValuesTest.php

use rstest::rstest;

use crate::support::merge;

#[rstest]
#[case::_0("m-[2px] m-[10px]", "m-[10px]")]
#[case::_1(
    "m-[2px] m-[11svmin] m-[12in] m-[13lvi] m-[14vb] m-[15vmax] m-[16mm] m-[17%] m-[18em] m-[19px] m-[10dvh]",
    "m-[10dvh]"
)]
#[case::_2(
    "h-[10px] h-[11cqw] h-[12cqh] h-[13cqi] h-[14cqb] h-[15cqmin] h-[16cqmax]",
    "h-[16cqmax]"
)]
#[case::_3("z-20 z-[99]", "z-[99]")]
#[case::_4("my-[2px] m-[10rem]", "m-[10rem]")]
#[case::_5("cursor-pointer cursor-[grab]", "cursor-[grab]")]
#[case::_6(
    "m-[2px] m-[calc(100%-var(--arbitrary))]",
    "m-[calc(100%-var(--arbitrary))]"
)]
#[case::_7(
    "m-[2px] m-[length:var(--mystery-var)]",
    "m-[length:var(--mystery-var)]"
)]
#[case::_8("opacity-10 opacity-[0.025]", "opacity-[0.025]")]
#[case::_9("scale-75 scale-[1.7]", "scale-[1.7]")]
#[case::_10("brightness-90 brightness-[1.75]", "brightness-[1.75]")]
#[case::_11("min-h-[0.5px] min-h-[0]", "min-h-[0]")]
#[case::_12("text-[0.5px] text-[color:0]", "text-[0.5px] text-[color:0]")]
#[case::_13("text-[0.5px] text-(--my-0)", "text-[0.5px] text-(--my-0)")]
fn testItHandlesSimpleConflictsWithArbitraryValuesCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("hover:m-[2px] hover:m-[length:var(--c)]", "hover:m-[length:var(--c)]")]
#[case::_1(
    "hover:focus:m-[2px] focus:hover:m-[length:var(--c)]",
    "focus:hover:m-[length:var(--c)]"
)]
#[case::_2(
    "border-b border-[color:rgb(var(--color-gray-500-rgb)/50%))]",
    "border-b border-[color:rgb(var(--color-gray-500-rgb)/50%))]"
)]
#[case::_3(
    "border-[color:rgb(var(--color-gray-500-rgb)/50%))] border-b",
    "border-[color:rgb(var(--color-gray-500-rgb)/50%))] border-b"
)]
#[case::_4(
    "border-b border-[color:rgb(var(--color-gray-500-rgb)/50%))] border-some-coloooor",
    "border-b border-some-coloooor"
)]
fn testItHandlesArbitraryLengthConflictsWithLabelsAndModifiersCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("hover:m-[2px] hover:m-[length:var(--c)]", "hover:m-[length:var(--c)]")]
#[case::_1(
    "hover:focus:m-[2px] focus:hover:m-[length:var(--c)]",
    "focus:hover:m-[length:var(--c)]"
)]
#[case::_2(
    "border-b border-[color:rgb(var(--color-gray-500-rgb)/50%))]",
    "border-b border-[color:rgb(var(--color-gray-500-rgb)/50%))]"
)]
#[case::_3(
    "border-[color:rgb(var(--color-gray-500-rgb)/50%))] border-b",
    "border-[color:rgb(var(--color-gray-500-rgb)/50%))] border-b"
)]
#[case::_4(
    "border-b border-[color:rgb(var(--color-gray-500-rgb)/50%))] border-some-coloooor",
    "border-b border-some-coloooor"
)]
fn testItHandlesComplexArbitraryValueConflictsCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0(
    "mt-2 mt-[calc(theme(fontSize.4xl)/1.125)]",
    "mt-[calc(theme(fontSize.4xl)/1.125)]"
)]
#[case::_1(
    "p-2 p-[calc(theme(fontSize.4xl)/1.125)_10px]",
    "p-[calc(theme(fontSize.4xl)/1.125)_10px]"
)]
#[case::_2(
    "mt-2 mt-[length:theme(someScale.someValue)]",
    "mt-[length:theme(someScale.someValue)]"
)]
#[case::_3(
    "mt-2 mt-[theme(someScale.someValue)]",
    "mt-[theme(someScale.someValue)]"
)]
#[case::_4(
    "text-2xl text-[length:theme(someScale.someValue)]",
    "text-[length:theme(someScale.someValue)]"
)]
#[case::_5(
    "text-2xl text-[calc(theme(fontSize.4xl)/1.125)]",
    "text-[calc(theme(fontSize.4xl)/1.125)]"
)]
#[case::_6(
    "bg-cover bg-[percentage:30%] bg-[length:200px_100px]",
    "bg-[percentage:30%] bg-[length:200px_100px]"
)]
#[case::_7(
    "bg-none bg-[url(.)] bg-[image:.] bg-[url:.] bg-[linear-gradient(.)] bg-linear-to-r",
    "bg-linear-to-r"
)]
#[case::_8(
    "border-[color-mix(in_oklab,var(--background),var(--calendar-color)_30%)] border",
    "border-[color-mix(in_oklab,var(--background),var(--calendar-color)_30%)] border"
)]
#[case::_9("font-[400] font-[600]", "font-[600]")]
#[case::_10("font-[var(--a)] font-[var(--b)]", "font-[var(--b)]")]
#[case::_11("font-[weight:var(--a)] font-[var(--b)]", "font-[var(--b)]")]
#[case::_12("font-[400] font-[weight:var(--b)]", "font-[weight:var(--b)]")]
#[case::_13(
    "font-[weight:var(--a)] font-[weight:var(--b)]",
    "font-[weight:var(--b)]"
)]
#[case::_14(
    "font-[family-name:var(--a)] font-[var(--b)]",
    "font-[family-name:var(--a)] font-[var(--b)]"
)]
fn testItHandlesAmbiguousArbitraryValuesCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0(
    "bg-red bg-(--other-red) bg-bottom bg-(position:-my-pos)",
    "bg-(--other-red) bg-(position:-my-pos)"
)]
#[case::_1(
    "shadow-xs shadow-(shadow:--something) shadow-red shadow-(--some-other-shadow) shadow-(color:--some-color)",
    "shadow-(--some-other-shadow) shadow-(color:--some-color)"
)]
#[case::_2("font-(--a) font-(--b)", "font-(--b)")]
#[case::_3("font-(weight:--a) font-(--b)", "font-(--b)")]
#[case::_4(
    "font-(family-name:--a) font-(--b)",
    "font-(family-name:--a) font-(--b)"
)]
fn testItHandlesArbitraryCustomPropertiesProviderCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0(
    "border-[2px] border-[0.85px] border-[#ff0000] border-[#0000ff]",
    "border-[0.85px] border-[#0000ff]"
)]
fn testItHandlesAmbiguousNonConflictingArbitraryValuesCorrectly(
    #[case] input: &str,
    #[case] output: &str,
) {
    assert_eq!(output, merge(input));
}

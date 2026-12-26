//! Upstream: tales-from-a-dev/tailwind-merge-php tests/Feature/TailwindCssVersionsTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_tales_from_a_dev_tailwind_merge_php::{TailwindMerge, TailwindMergeInterface};
use rstest::rstest;

use crate::support::{list, merge};

#[rstest]
#[case::_0(Value::from("text-red text-lg/7 text-lg/8"), "text-red text-lg/8")]
#[case::_1(list(&["start-0 start-1", "end-0 end-1", "ps-0 ps-1 pe-0 pe-1", "ms-0 ms-1 me-0 me-1", "rounded-s-sm rounded-s-md rounded-e-sm rounded-e-md", "rounded-ss-sm rounded-ss-md rounded-ee-sm rounded-ee-md"]), "start-1 end-1 ps-1 pe-1 ms-1 me-1 rounded-s-md rounded-e-md rounded-ss-md rounded-ee-md")]
#[case::_2(
    Value::from(
        "start-0 end-0 inset-0 ps-0 pe-0 p-0 ms-0 me-0 m-0 rounded-ss rounded-es rounded-s"
    ),
    "inset-0 p-0 m-0 rounded-s"
)]
#[case::_3(Value::from("hyphens-auto hyphens-manual"), "hyphens-manual")]
#[case::_4(
    Value::from(
        "from-0% from-10% from-[12.5%] via-0% via-10% via-[12.5%] to-0% to-10% to-[12.5%]"
    ),
    "from-[12.5%] via-[12.5%] to-[12.5%]"
)]
#[case::_5(Value::from("from-0% from-red"), "from-0% from-red")]
#[case::_6(
    Value::from("list-image-none list-image-[url(./my-image.png)] list-image-[var(--value)]"),
    "list-image-[var(--value)]"
)]
#[case::_7(Value::from("caption-top caption-bottom"), "caption-bottom")]
#[case::_8(
    Value::from("line-clamp-2 line-clamp-none line-clamp-[10]"),
    "line-clamp-[10]"
)]
#[case::_9(
    Value::from("delay-150 delay-0 duration-150 duration-0"),
    "delay-0 duration-0"
)]
#[case::_10(
    Value::from("justify-normal justify-center justify-stretch"),
    "justify-stretch"
)]
#[case::_11(
    Value::from("content-normal content-center content-stretch"),
    "content-stretch"
)]
#[case::_12(
    Value::from("whitespace-nowrap whitespace-break-spaces"),
    "whitespace-break-spaces"
)]
fn testItHandlesV33FeaturesCorrectly(#[case] input: Value, #[case] output: &str) {
    assert_eq!(output, TailwindMerge::default().merge(&[input]).unwrap());
}

#[rstest]
#[case::_0(Value::from("text-red text-lg/7 text-lg/8"), "text-red text-lg/8")]
#[case::_1(list(&["start-0 start-1", "end-0 end-1", "ps-0 ps-1 pe-0 pe-1", "ms-0 ms-1 me-0 me-1", "rounded-s-sm rounded-s-md rounded-e-sm rounded-e-md", "rounded-ss-sm rounded-ss-md rounded-ee-sm rounded-ee-md"]), "start-1 end-1 ps-1 pe-1 ms-1 me-1 rounded-s-md rounded-e-md rounded-ss-md rounded-ee-md")]
#[case::_2(
    Value::from(
        "start-0 end-0 inset-0 ps-0 pe-0 p-0 ms-0 me-0 m-0 rounded-ss rounded-es rounded-s"
    ),
    "inset-0 p-0 m-0 rounded-s"
)]
#[case::_3(Value::from("hyphens-auto hyphens-manual"), "hyphens-manual")]
#[case::_4(
    Value::from(
        "from-0% from-10% from-[12.5%] via-0% via-10% via-[12.5%] to-0% to-10% to-[12.5%]"
    ),
    "from-[12.5%] via-[12.5%] to-[12.5%]"
)]
#[case::_5(Value::from("from-0% from-red"), "from-0% from-red")]
#[case::_6(
    Value::from("list-image-none list-image-[url(./my-image.png)] list-image-[var(--value)]"),
    "list-image-[var(--value)]"
)]
#[case::_7(Value::from("caption-top caption-bottom"), "caption-bottom")]
#[case::_8(
    Value::from("line-clamp-2 line-clamp-none line-clamp-[10]"),
    "line-clamp-[10]"
)]
#[case::_9(
    Value::from("delay-150 delay-0 duration-150 duration-0"),
    "delay-0 duration-0"
)]
#[case::_10(
    Value::from("justify-normal justify-center justify-stretch"),
    "justify-stretch"
)]
#[case::_11(
    Value::from("content-normal content-center content-stretch"),
    "content-stretch"
)]
#[case::_12(
    Value::from("whitespace-nowrap whitespace-break-spaces"),
    "whitespace-break-spaces"
)]
fn testItHandlesV34FeaturesCorrectly(#[case] input: Value, #[case] output: &str) {
    assert_eq!(output, TailwindMerge::default().merge(&[input]).unwrap());
}

#[rstest]
#[case::_0("transform-3d transform-flat", "transform-flat")]
#[case::_1(
    "rotate-12 rotate-x-2 rotate-none rotate-y-3",
    "rotate-x-2 rotate-none rotate-y-3"
)]
#[case::_2(
    "perspective-dramatic perspective-none perspective-midrange",
    "perspective-midrange"
)]
#[case::_3(
    "perspective-origin-center perspective-origin-top-left",
    "perspective-origin-top-left"
)]
#[case::_4("bg-linear-to-r bg-linear-45", "bg-linear-45")]
#[case::_5("bg-linear-to-r bg-radial-[something] bg-conic-10", "bg-conic-10")]
#[case::_6("bg-conic bg-conic-10", "bg-conic-10")]
#[case::_7("bg-conic-10 bg-conic", "bg-conic")]
#[case::_8("bg-radial bg-conic/decreasing", "bg-conic/decreasing")]
#[case::_9("bg-red-500 bg-conic", "bg-red-500 bg-conic")]
#[case::_10(
    "ring-4 ring-orange inset-ring inset-ring-3 inset-ring-blue",
    "ring-4 ring-orange inset-ring-3 inset-ring-blue"
)]
#[case::_11("field-sizing-content field-sizing-fixed", "field-sizing-fixed")]
#[case::_12("scheme-normal scheme-dark", "scheme-dark")]
#[case::_13(
    "font-stretch-expanded font-stretch-[66.66%] font-stretch-50%",
    "font-stretch-50%"
)]
#[case::_14("shadow-inner shadow-lg", "shadow-lg")]
#[case::_15("shadow-lg shadow-inner", "shadow-inner")]
#[case::_16("shadow-initial shadow-inner", "shadow-initial shadow-inner")]
fn testItHandlesV40FeaturesCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("inset-s-1 inset-s-2", "inset-s-2")]
#[case::_1("inset-e-1 inset-e-2", "inset-e-2")]
#[case::_2("inset-bs-1 inset-bs-2", "inset-bs-2")]
#[case::_3("inset-be-1 inset-be-2", "inset-be-2")]
#[case::_4("start-1 inset-s-2", "inset-s-2")]
#[case::_5("inset-s-1 start-2", "start-2")]
#[case::_6("end-1 inset-e-2", "inset-e-2")]
#[case::_7("inset-e-1 end-2", "end-2")]
#[case::_8("inset-s-1 inset-e-2 inset-bs-3 inset-be-4 inset-0", "inset-0")]
#[case::_9("inset-0 inset-s-1 inset-bs-1", "inset-0 inset-s-1 inset-bs-1")]
#[case::_10("inset-y-1 inset-bs-2 inset-be-3", "inset-y-1 inset-bs-2 inset-be-3")]
#[case::_11(
    "top-1 inset-bs-2 bottom-3 inset-be-4",
    "top-1 inset-bs-2 bottom-3 inset-be-4"
)]
#[case::_12("pbs-1 pbs-2", "pbs-2")]
#[case::_13("pbe-1 pbe-2", "pbe-2")]
#[case::_14("mbs-1 mbs-2", "mbs-2")]
#[case::_15("mbe-1 mbe-2", "mbe-2")]
#[case::_16("pt-1 pbs-2", "pt-1 pbs-2")]
#[case::_17("pb-1 pbe-2", "pb-1 pbe-2")]
#[case::_18("mt-1 mbs-2", "mt-1 mbs-2")]
#[case::_19("mb-1 mbe-2", "mb-1 mbe-2")]
#[case::_20("p-0 pbs-1 pbe-1", "p-0 pbs-1 pbe-1")]
#[case::_21("pbs-1 pbe-1 p-0", "p-0")]
#[case::_22("m-0 mbs-1 mbe-1", "m-0 mbs-1 mbe-1")]
#[case::_23("mbs-1 mbe-1 m-0", "m-0")]
#[case::_24("py-1 pbs-2 pbe-3", "py-1 pbs-2 pbe-3")]
#[case::_25("my-1 mbs-2 mbe-3", "my-1 mbs-2 mbe-3")]
#[case::_26("scroll-pbs-1 scroll-pbs-2", "scroll-pbs-2")]
#[case::_27("scroll-pbe-1 scroll-pbe-2", "scroll-pbe-2")]
#[case::_28("scroll-mbs-1 scroll-mbs-2", "scroll-mbs-2")]
#[case::_29("scroll-mbe-1 scroll-mbe-2", "scroll-mbe-2")]
#[case::_30("scroll-pt-1 scroll-pbs-2", "scroll-pt-1 scroll-pbs-2")]
#[case::_31("scroll-pb-1 scroll-pbe-2", "scroll-pb-1 scroll-pbe-2")]
#[case::_32("scroll-mt-1 scroll-mbs-2", "scroll-mt-1 scroll-mbs-2")]
#[case::_33("scroll-mb-1 scroll-mbe-2", "scroll-mb-1 scroll-mbe-2")]
#[case::_34(
    "scroll-p-0 scroll-pbs-1 scroll-pbe-1",
    "scroll-p-0 scroll-pbs-1 scroll-pbe-1"
)]
#[case::_35("scroll-pbs-1 scroll-pbe-1 scroll-p-0", "scroll-p-0")]
#[case::_36(
    "scroll-m-0 scroll-mbs-1 scroll-mbe-1",
    "scroll-m-0 scroll-mbs-1 scroll-mbe-1"
)]
#[case::_37("scroll-mbs-1 scroll-mbe-1 scroll-m-0", "scroll-m-0")]
#[case::_38(
    "scroll-py-1 scroll-pbs-2 scroll-pbe-3",
    "scroll-py-1 scroll-pbs-2 scroll-pbe-3"
)]
#[case::_39(
    "scroll-my-1 scroll-mbs-2 scroll-mbe-3",
    "scroll-my-1 scroll-mbs-2 scroll-mbe-3"
)]
#[case::_40("border-bs-1 border-bs-2", "border-bs-2")]
#[case::_41("border-be-1 border-be-2", "border-be-2")]
#[case::_42("border-bs-red border-bs-blue", "border-bs-blue")]
#[case::_43("border-be-red border-be-blue", "border-be-blue")]
#[case::_44("border-2 border-bs-4 border-be-6", "border-2 border-bs-4 border-be-6")]
#[case::_45("border-bs-4 border-be-6 border-2", "border-2")]
#[case::_46(
    "border-red border-bs-blue border-be-green",
    "border-red border-bs-blue border-be-green"
)]
#[case::_47("border-bs-blue border-be-green border-red", "border-red")]
#[case::_48(
    "border-y-2 border-bs-4 border-be-6",
    "border-y-2 border-bs-4 border-be-6"
)]
#[case::_49(
    "border-t-2 border-bs-4 border-b-6 border-be-8",
    "border-t-2 border-bs-4 border-b-6 border-be-8"
)]
#[case::_50(
    "border-y-red border-bs-blue border-be-green",
    "border-y-red border-bs-blue border-be-green"
)]
#[case::_51("inline-1/2 inline-3/4", "inline-3/4")]
#[case::_52("block-1/2 block-3/4", "block-3/4")]
#[case::_53("min-inline-auto min-inline-full", "min-inline-full")]
#[case::_54("max-inline-none max-inline-10", "max-inline-10")]
#[case::_55("min-block-auto min-block-lh min-block-10", "min-block-10")]
#[case::_56("max-block-none max-block-lh max-block-10", "max-block-10")]
#[case::_57("inline-2xl inline-3xl", "inline-3xl")]
#[case::_58("min-inline-xs min-inline-1/2", "min-inline-1/2")]
#[case::_59("max-inline-svw max-inline-xl", "max-inline-xl")]
#[case::_60("w-10 inline-20", "w-10 inline-20")]
#[case::_61("h-10 block-20", "h-10 block-20")]
#[case::_62("size-10 inline-20 block-30", "size-10 inline-20 block-30")]
#[case::_63("min-w-10 min-inline-20", "min-w-10 min-inline-20")]
#[case::_64("max-h-10 max-block-20", "max-h-10 max-block-20")]
#[case::_65(
    "font-features-[\"smcp\"] font-features-[\"onum\"]",
    "font-features-[\"onum\"]"
)]
#[case::_66(
    "font-features-[var(--font-features)] font-features-[\"liga\",\"dlig\"]",
    "font-features-[\"liga\",\"dlig\"]"
)]
#[case::_67(
    "tabular-nums font-features-[\"smcp\"]",
    "tabular-nums font-features-[\"smcp\"]"
)]
#[case::_68(
    "font-features-[\"smcp\"] normal-nums",
    "font-features-[\"smcp\"] normal-nums"
)]
#[case::_69(
    "font-sans font-features-[\"smcp\"]",
    "font-sans font-features-[\"smcp\"]"
)]
#[case::_70("aspect-8/11 aspect-8.5/11", "aspect-8.5/11")]
#[case::_71("w-8/11 w-8.5/11", "w-8.5/11")]
#[case::_72("inset-1/2 inset-1.25/2.5", "inset-1.25/2.5")]
fn testItHandlesV42FeaturesCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

#[rstest]
#[case::_0("scrollbar-auto scrollbar-thin scrollbar-none", "scrollbar-none")]
#[case::_1("scrollbar-thin scrollbar-auto", "scrollbar-auto")]
#[case::_2("zoom-100 zoom-125", "zoom-125")]
#[case::_3("zoom-[1.5] zoom-100", "zoom-100")]
#[case::_4("tab-4 tab-8", "tab-8")]
#[case::_5("tab-[4] tab-4", "tab-4")]
#[case::_6("@container @container-size", "@container-size")]
#[case::_7("@container-normal @container-size", "@container-size")]
#[case::_8("@container-size @container", "@container")]
#[case::_9("@container/sidebar @container/main", "@container/main")]
#[case::_10("@container-size/sidebar @container-size/main", "@container-size/main")]
#[case::_11(
    "@container-normal/sidebar @container-normal/main",
    "@container-normal/main"
)]
#[case::_12("@container @container/sidebar", "@container/sidebar")]
#[case::_13("@container-size @container-size/main", "@container-size/main")]
#[case::_14("text-lg text-[1rex]", "text-[1rex]")]
#[case::_15("text-red-500 text-[1rex]", "text-red-500 text-[1rex]")]
#[case::_16("text-lg text-[1ic] text-[1rcap] text-[1dvmin]", "text-[1dvmin]")]
#[case::_17("border-2 border-[1rch]", "border-[1rch]")]
#[case::_18("border-red-500 border-[1ric]", "border-red-500 border-[1ric]")]
#[case::_19("text-lg text-[2Q]", "text-[2Q]")]
#[case::_20("text-red-500 text-[2Q]", "text-red-500 text-[2Q]")]
#[case::_21("text-lg text-[--spacing(4)]", "text-[--spacing(4)]")]
#[case::_22("text-[--spacing(4)] text-red-500", "text-[--spacing(4)] text-red-500")]
#[case::_23("border-2 border-[--spacing(1)]", "border-[--spacing(1)]")]
#[case::_24("text-red-500 text-[--alpha(red/20%)]", "text-[--alpha(red/20%)]")]
#[case::_25("text-[--alpha(red/20%)] text-lg", "text-[--alpha(red/20%)] text-lg")]
#[case::_26(
    "hover:!text-lg hover:!text-[--spacing(4)]",
    "hover:!text-[--spacing(4)]"
)]
fn testItHandlesV43FeaturesCorrectly(#[case] input: &str, #[case] output: &str) {
    assert_eq!(output, merge(input));
}

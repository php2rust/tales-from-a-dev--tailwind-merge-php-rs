//! The tests, built as one binary: each `tests/*.rs` file is a module.
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    non_snake_case,
    reason = "test code; a panic is a test failure, and test names are PHPUnit's"
)]

mod support;

/// tests/Feature.
mod feature {
    mod arbitrary_properties_test;
    mod arbitrary_values_test;
    mod arbitrary_variants_test;
    mod class_group_conflicts_test;
    mod colors_test;
    mod conflicts_across_class_groups_test;
    mod content_utilities_test;
    mod corpus_parity_test;
    mod default_config_test;
    mod generated_test;
    mod grammar_additions_test;
    mod important_modifier_test;
    mod modifiers_test;
    mod negative_values_test;
    mod non_conflicting_classes_test;
    mod non_tailwind_classes_test;
    mod per_side_border_colors_test;
    mod prefixes_test;
    mod pseudo_variants_test;
    mod standalone_classes_test;
    mod tailwind_css_versions_test;
    mod tailwind_merge_test;
    mod theme_test;
    mod upstream_config_parity_test;
    mod whitespace_test;
}

/// tests/Unit.
mod unit {
    mod cache_test;
    mod class_list_merger_test;
    mod class_map_compiler_test;
    mod class_map_test;
    mod config_test;
    mod lru_cache_test;
    mod upstream_class_map_test;

    /// tests/Unit/Validators.
    mod validators {
        mod any_non_arbitrary_validator_test;
        mod any_validator_test;
        mod arbitrary_value_family_name_validator_test;
        mod arbitrary_value_image_validator_test;
        mod arbitrary_value_length_validator_test;
        mod arbitrary_value_number_validator_test;
        mod arbitrary_value_position_validator_test;
        mod arbitrary_value_shadow_validator_test;
        mod arbitrary_value_size_validator_test;
        mod arbitrary_value_validator_test;
        mod arbitrary_value_weight_validator_test;
        mod arbitrary_variable_family_name_validator_test;
        mod arbitrary_variable_image_validator_test;
        mod arbitrary_variable_length_validator_test;
        mod arbitrary_variable_position_validator_test;
        mod arbitrary_variable_shadow_validator_test;
        mod arbitrary_variable_size_validator_test;
        mod arbitrary_variable_validator_test;
        mod arbitrary_variable_weight_validator_test;
        mod fraction_validator_test;
        mod integer_validator_test;
        mod length_validator_test;
        mod named_container_query_validator_test;
        mod number_validator_test;
        mod percent_validator_test;
        mod tshirt_size_validator_test;
    }
}

//! The validators: the class name values a class group accepts beyond its
//! literal parts.
//!
//! Upstream: tales-from-a-dev/tailwind-merge-php src/Validators/ValidatorInterface.php src/Validators/ValidatesArbitraryValue.php src/Validators/ValidateArbitraryVariable.php src/Validators/AnyNonArbitraryValidator.php src/Validators/AnyValidator.php src/Validators/ArbitraryValueFamilyNameValidator.php src/Validators/ArbitraryValueImageValidator.php src/Validators/ArbitraryValueLengthValidator.php src/Validators/ArbitraryValueNumberValidator.php src/Validators/ArbitraryValuePositionValidator.php src/Validators/ArbitraryValueShadowValidator.php src/Validators/ArbitraryValueSizeValidator.php src/Validators/ArbitraryValueValidator.php src/Validators/ArbitraryValueWeightValidator.php src/Validators/ArbitraryVariableFamilyNameValidator.php src/Validators/ArbitraryVariableImageValidator.php src/Validators/ArbitraryVariableLengthValidator.php src/Validators/ArbitraryVariablePositionValidator.php src/Validators/ArbitraryVariableShadowValidator.php src/Validators/ArbitraryVariableSizeValidator.php src/Validators/ArbitraryVariableValidator.php src/Validators/ArbitraryVariableWeightValidator.php src/Validators/FractionValidator.php src/Validators/IntegerValidator.php src/Validators/LengthValidator.php src/Validators/NamedContainerQueryValidator.php src/Validators/NumberValidator.php src/Validators/PercentValidator.php src/Validators/TshirtSizeValidator.php

use std::sync::OnceLock;

use php2rs_compatibility_tools::regex::{Groups, Pcre};
use php2rs_compatibility_tools::value::object::Closure;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value, numeric, ops};

/// `ValidatorInterface::ARBITRARY_VALUE_REGEX`.
pub const ARBITRARY_VALUE_REGEX: &str = r"/^\[(?:(\w[\w-]*):)?(.+)\]$/iu";
/// `ValidatorInterface::ARBITRARY_VARIABLE_REGEX`.
pub const ARBITRARY_VARIABLE_REGEX: &str = r"/^\((?:(\w[\w-]*):)?(.+)\)$/iu";
/// `ValidatorInterface::FRACTION_REGEX`.
pub const FRACTION_REGEX: &str = r"/^\d+(?:\.\d+)?\/\d+(?:\.\d+)?$/u";
/// `ValidatorInterface::T_SHIRT_UNIT_REGEX`.
pub const T_SHIRT_UNIT_REGEX: &str = r"/^(\d+(\.\d+)?)?(xs|sm|md|lg|xl)$/u";
/// `ValidatorInterface::LENGTH_UNIT_REGEX`.
pub const LENGTH_UNIT_REGEX: &str = r"/\d+(%|px|r?(em|ex|ch|ic|cap|lh)|[sdl]?v([hwib]|min|max)|pt|pc|in|cm|mm|Q|cq(w|h|i|b|min|max))|\b(calc|min|max|clamp)\(.+\)|^--spacing\(|^0$/u";
/// `ValidatorInterface::COLOR_FUNCTION_REGEX`.
pub const COLOR_FUNCTION_REGEX: &str =
    r"/^(rgba?|hsla?|hwb|(ok)?(lab|lch)|color-mix|color|light-dark|--alpha)\(.+\)$/u";
/// `ValidatorInterface::IMAGE_REGEX`.
pub const IMAGE_REGEX: &str = r"/^(url|image|image-set|cross-fade|element|(repeating-)?(linear|radial|conic)-gradient)\(.+\)$/u";
/// `ValidatorInterface::SHADOW_REGEX`.
pub const SHADOW_REGEX: &str =
    r"/^(inset_)?-?((\d+)?\.?(\d+)[a-z]+|0)_-?((\d+)?\.?(\d+)[a-z]+|0)/u";

/// The namespace of the validator classes.
const NAMESPACE: &str = "TalesFromADev\\TailwindMerge\\Validators\\";

/// `preg_match($pattern, $value, $matches, PREG_UNMATCHED_AS_NULL)`: the
/// groups of a match, `None` for no match and for a matching error (`1 !==
/// false`).
fn preg_match(pattern: &'static str, value: &str) -> Option<Groups> {
    static CACHE: OnceLock<Vec<(&'static str, Option<Pcre>)>> = OnceLock::new();
    let compiled = CACHE.get_or_init(|| {
        [
            ARBITRARY_VALUE_REGEX,
            ARBITRARY_VARIABLE_REGEX,
            FRACTION_REGEX,
            T_SHIRT_UNIT_REGEX,
            LENGTH_UNIT_REGEX,
            COLOR_FUNCTION_REGEX,
            IMAGE_REGEX,
            SHADOW_REGEX,
        ]
        .into_iter()
        .map(|pattern| (pattern, Pcre::new(pattern.as_bytes()).ok()))
        .collect()
    });
    let pcre = compiled
        .iter()
        .find(|(p, _)| *p == pattern)
        .and_then(|(_, pcre)| pcre.as_ref())?;
    pcre.captures_from(value.as_bytes(), 0).ok()?
}

/// `1 === preg_match($pattern, $value)`.
fn matches(pattern: &'static str, value: &str) -> bool {
    preg_match(pattern, value).is_some()
}

/// Group `index` of a match, `None` when it did not take part (`null` with
/// `PREG_UNMATCHED_AS_NULL`).
fn group<'a>(groups: &Groups, value: &'a str, index: usize) -> Option<&'a str> {
    groups
        .get(index)
        .copied()
        .flatten()
        .and_then(|(start, end)| value.get(start..end))
}

/// The first byte of `value` as a string (`$value[0] ?? ''`).
const fn first_byte(value: &str) -> Option<u8> {
    value.as_bytes().first().copied()
}

/// `ValidatesArbitraryValue::getIsArbitraryValue($value, $labels, $isLengthOnly)`.
fn get_is_arbitrary_value(value: &str, labels: &[&str], is_length_only: fn(&str) -> bool) -> bool {
    if first_byte(value) != Some(b'[') {
        return false;
    }

    let Some(groups) = preg_match(ARBITRARY_VALUE_REGEX, value) else {
        return false;
    };

    // Null check, not truthiness: in the upstream JS a "0" label is truthy.
    if let Some(label) = group(&groups, value, 1) {
        return labels.contains(&label);
    }

    is_length_only(group(&groups, value, 2).unwrap_or_default())
}

/// `ValidateArbitraryVariable::getIsArbitraryVariable($value, $labels, $shouldMatchNoLabel)`.
fn get_is_arbitrary_variable(value: &str, labels: &[&str], should_match_no_label: bool) -> bool {
    if first_byte(value) != Some(b'(') {
        return false;
    }

    let Some(groups) = preg_match(ARBITRARY_VARIABLE_REGEX, value) else {
        return false;
    };

    if let Some(label) = group(&groups, value, 1) {
        return labels.contains(&label);
    }

    should_match_no_label
}

/// `ValidatorInterface`: a static `validate($value)`.
pub trait ValidatorInterface {
    /// `validate($value)`.
    fn validate(value: &str) -> bool;
}

macro_rules! validators {
    ($($(#[$doc:meta])* $name:ident => $body:expr;)*) => {
        $(
            $(#[$doc])*
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            pub struct $name;

            impl ValidatorInterface for $name {
                fn validate(value: &str) -> bool {
                    let f: fn(&str) -> bool = $body;
                    f(value)
                }
            }
        )*

        /// A validator class, as `Validator::validate(...)` callables
        /// name them.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[expect(clippy::enum_variant_names, reason = "the variants are upstream's class names")]
        pub enum Validator {
            $(
                $(#[$doc])*
                $name,
            )*
        }

        impl Validator {
            /// Every validator class.
            pub const ALL: &[Self] = &[$(Self::$name),*];

            /// `<class>::validate($value)`.
            pub fn validate(self, value: &str) -> bool {
                match self {
                    $(Self::$name => $name::validate(value),)*
                }
            }

            /// The class name without its namespace.
            pub const fn short_name(self) -> &'static str {
                match self {
                    $(Self::$name => stringify!($name),)*
                }
            }
        }
    };
}

validators! {
    /// `AnyNonArbitraryValidator`.
    AnyNonArbitraryValidator => |value| match first_byte(value) {
        Some(b'[') => !matches(ARBITRARY_VALUE_REGEX, value),
        Some(b'(') => !matches(ARBITRARY_VARIABLE_REGEX, value),
        _ => true,
    };
    /// `AnyValidator`.
    AnyValidator => |_| true;
    /// `ArbitraryValueFamilyNameValidator`.
    ArbitraryValueFamilyNameValidator => |value| get_is_arbitrary_value(value, &["family-name"], |_| false);
    /// `ArbitraryValueImageValidator`.
    ArbitraryValueImageValidator => |value| get_is_arbitrary_value(value, &["image", "url"], |v| matches(IMAGE_REGEX, v));
    /// `ArbitraryValueLengthValidator`.
    ArbitraryValueLengthValidator => |value| get_is_arbitrary_value(value, &["length"], |v| {
        matches(LENGTH_UNIT_REGEX, v) && !matches(COLOR_FUNCTION_REGEX, v)
    });
    /// `ArbitraryValueNumberValidator`.
    ArbitraryValueNumberValidator => |value| get_is_arbitrary_value(value, &["number"], NumberValidator::validate);
    /// `ArbitraryValuePositionValidator`.
    ArbitraryValuePositionValidator => |value| get_is_arbitrary_value(value, &["position", "percentage"], |_| false);
    /// `ArbitraryValueShadowValidator`.
    ArbitraryValueShadowValidator => |value| get_is_arbitrary_value(value, &["shadow"], |v| matches(SHADOW_REGEX, v));
    /// `ArbitraryValueSizeValidator`.
    ArbitraryValueSizeValidator => |value| get_is_arbitrary_value(value, &["length", "size", "bg-size"], |_| false);
    /// `ArbitraryValueValidator`.
    ArbitraryValueValidator => |value| first_byte(value) == Some(b'[') && matches(ARBITRARY_VALUE_REGEX, value);
    /// `ArbitraryValueWeightValidator`.
    ArbitraryValueWeightValidator => |value| get_is_arbitrary_value(value, &["number", "weight"], |_| true);
    /// `ArbitraryVariableFamilyNameValidator`.
    ArbitraryVariableFamilyNameValidator => |value| get_is_arbitrary_variable(value, &["family-name"], false);
    /// `ArbitraryVariableImageValidator`.
    ArbitraryVariableImageValidator => |value| get_is_arbitrary_variable(value, &["image", "url"], false);
    /// `ArbitraryVariableLengthValidator`.
    ArbitraryVariableLengthValidator => |value| get_is_arbitrary_variable(value, &["length"], false);
    /// `ArbitraryVariablePositionValidator`.
    ArbitraryVariablePositionValidator => |value| get_is_arbitrary_variable(value, &["position", "percentage"], false);
    /// `ArbitraryVariableShadowValidator`.
    ArbitraryVariableShadowValidator => |value| get_is_arbitrary_variable(value, &["shadow"], true);
    /// `ArbitraryVariableSizeValidator`.
    ArbitraryVariableSizeValidator => |value| get_is_arbitrary_variable(value, &["length", "size", "bg-size"], false);
    /// `ArbitraryVariableValidator`.
    ArbitraryVariableValidator => |value| first_byte(value) == Some(b'(') && matches(ARBITRARY_VARIABLE_REGEX, value);
    /// `ArbitraryVariableWeightValidator`.
    ArbitraryVariableWeightValidator => |value| get_is_arbitrary_variable(value, &["number", "weight"], true);
    /// `FractionValidator`.
    FractionValidator => |value| matches(FRACTION_REGEX, value);
    /// `IntegerValidator`: `(string) (int) $value === $value`.
    IntegerValidator => |value| ops::to_int(&Value::from(value)).to_string() == value;
    /// `LengthValidator`.
    LengthValidator => |value| {
        NumberValidator::validate(value)
            || matches!(value, "px" | "full" | "screen")
            || matches(FRACTION_REGEX, value)
    };
    /// `NamedContainerQueryValidator`.
    NamedContainerQueryValidator => |value| {
        let Some(rest) = value.strip_prefix("@container") else {
            return false;
        };
        let rest = rest.as_bytes();
        (rest.starts_with(b"/") && rest.len() > 1)
            || (rest.starts_with(b"-size/") && rest.len() > 6)
            || (rest.starts_with(b"-normal/") && rest.len() > 8)
    };
    /// `NumberValidator`: `is_numeric($value)`.
    NumberValidator => |value| numeric::is_numeric(value.as_bytes());
    /// `PercentValidator`.
    PercentValidator => |value| value
        .strip_suffix('%')
        .is_some_and(NumberValidator::validate);
    /// `TshirtSizeValidator`.
    TshirtSizeValidator => |value| matches(T_SHIRT_UNIT_REGEX, value);
}

impl Validator {
    /// The class name (`FooValidator::class`).
    pub fn class(self) -> String {
        format!("{NAMESPACE}{}", self.short_name())
    }

    /// The validator of a class name without its namespace.
    pub fn from_short_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|validator| validator.short_name() == name)
    }

    /// `<class>::validate(...)`: the first-class callable, as a PHP value.
    pub fn callable(self) -> Value {
        Value::new_object(ValidatorClosure(self))
    }
}

/// The `\Closure` of `<class>::validate(...)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValidatorClosure(pub Validator);

impl PhpObject for ValidatorClosure {
    fn class(&self) -> &'static str {
        "Closure"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

/// A class definition callable: `<Validator>::validate(...)` or a
/// `\Closure` (called with the class name rest; its result is truthy).
#[derive(Debug, Clone)]
pub enum Callable {
    /// `<Validator>::validate(...)`.
    Validator(Validator),
    /// Any other closure.
    Closure(Value),
}

impl Callable {
    /// The callable of a value, if it is one (`is_callable()` for the
    /// values class definitions hold).
    pub fn of(value: &Value) -> Option<Self> {
        let object = value.as_object()?;
        if let Some(ValidatorClosure(validator)) = object.downcast_ref::<ValidatorClosure>() {
            return Some(Self::Validator(*validator));
        }
        object
            .downcast_ref::<Closure>()
            .map(|_| Self::Closure(value.clone()))
    }

    /// `$callable($value)`: whether the result is truthy, or what a closure
    /// throws.
    pub fn call(&self, value: &str) -> Result<bool, Thrown> {
        match self {
            Self::Validator(validator) => Ok(validator.validate(value)),
            Self::Closure(closure) => match closure
                .as_object()
                .and_then(|object| object.downcast_ref::<Closure>())
            {
                Some(closure) => Ok(closure.call(&[Value::from(value)])?.is_truthy()),
                None => Ok(false),
            },
        }
    }

    /// The callable as a PHP value.
    pub fn to_value(&self) -> Value {
        match self {
            Self::Validator(validator) => validator.callable(),
            Self::Closure(closure) => closure.clone(),
        }
    }
}

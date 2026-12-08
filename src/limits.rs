// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Various numeric limits specific to finite, extended, float numbers and more.

use core::num::{Saturating, Wrapping};

use crate::types::{NanmaxOrdered, NanminOrdered, Object};

/// Kit of limits for a floating-point numeric type.
pub trait FloatLimits:
    Limits
    + Digits
    + MantissaDigits
    + Epsilon
    + MinExponent
    + MaxExponent
    + MinBase10Exponent
    + MaxBase10Exponent
{
}
impl<
    T: Limits
        + Digits
        + MantissaDigits
        + Epsilon
        + MinExponent
        + MaxExponent
        + MinBase10Exponent
        + MaxBase10Exponent,
> FloatLimits for T
{
}

/// Approximate number of significant digits in base 10 of a floating-point type.
///
/// This is the maximum `x` such that any decimal number with `x` significant
/// digits can be converted to this type and back without loss.
///
/// Equal to `floor(log10(2^(MANTISSA_DIGITS − 1)))`.
///
/// This trait is only available for floating-point types. It would make no
/// sense for integer types, since their accuracy is the same for any number
/// of digits.
pub trait Digits {
    /// Approximate number of significant digits in base 10 of a floating-point type.
    const DIGITS: u32;
}

impl_simple_trait_as_trait!(Digits; [Object, NanminOrdered, NanmaxOrdered]; {
    const DIGITS: u32 = <B as Digits>::DIGITS;

});

impl_simple_trait_as_inherent!(Digits; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Approximate number of significant digits in base 10 of a floating-point type.
    pub const DIGITS: u32 = <B as Digits>::DIGITS;

});

/// Number of significant digits in base 2 of a floating-point type.
///
/// Note that the size of the mantissa in the bitwise representation is one
/// smaller than this since the leading 1 is not stored explicitly.
///
/// This trait is only available for floating-point types. It would make no
/// sense for integer types, since their accuracy is the same for any number
/// of digits.
pub trait MantissaDigits {
    /// Number of significant digits in base 2 of a floating-point type.
    const MANTISSA_DIGITS: u32;
}

impl_simple_trait_as_trait!(MantissaDigits; [Object, NanminOrdered, NanmaxOrdered]; {
    const MANTISSA_DIGITS: u32 = <B as MantissaDigits>::MANTISSA_DIGITS;

});

impl_simple_trait_as_inherent!(MantissaDigits; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Number of significant digits in base 2 of a floating-point type.
    pub const MANTISSA_DIGITS: u32 = <B as MantissaDigits>::MANTISSA_DIGITS;

});

/// [Machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon) value for
/// this floating-point type.
///
/// This is the difference between 1.0 and the next larger representable number.
///
/// This trait is only available for floating-point types. It would make no
/// sense for integer types, since their accuracy is the same for any number
/// of digits.
pub trait Epsilon {
    /// [Machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon) value
    /// for this floating-point type.
    const EPSILON: Self;
}

impl_simple_trait_as_trait!(Epsilon; [Object, NanminOrdered, NanmaxOrdered]; {
    const EPSILON: Self = Self(<B as Epsilon>::EPSILON);

});

impl_simple_trait_as_inherent!(Epsilon; [Object, NanminOrdered, NanmaxOrdered]; {
    /// [Machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon) value
    /// for this floating-point type.
    pub const EPSILON: Self = Self(<B as Epsilon>::EPSILON);

});

/// The minimum base-2 exponent according to the C definition.
///
/// AssocConstOne greater than the minimum possible normal power of 2 exponent for a
/// significand bounded by 1 ≤ x < 2 (i.e. the IEEE definition).
///
/// This corresponds to the exact minimum possible normal power of 2 exponent
/// for a significand bounded by 0.5 ≤ x < 1 (i.e. the C definition). In other
/// words, all normal numbers representable by this type are greater than or
/// equal to 0.5×2^MIN_EXPONENT.
pub trait MinExponent {
    /// The minimum base-2 exponent according to C definition.
    const MIN_EXPONENT: i32;
}

impl_simple_trait_as_trait!(MinExponent; [Object, NanminOrdered, NanmaxOrdered]; {
    const MIN_EXPONENT: i32 = <B as MinExponent>::MIN_EXPONENT;

});

impl_simple_trait_as_inherent!(MinExponent; [Object, NanminOrdered, NanmaxOrdered]; {
    /// The minimum base-2 exponent according to C definition.
    pub const MIN_EXPONENT: i32 = <B as MinExponent>::MIN_EXPONENT;

});

/// The maximum base-2 exponent according to the C definition.
///
/// AssocConstOne greater than the maximum possible power of 2 exponent for a significand
/// bounded by 1 ≤ x < 2 (i.e. the IEEE definition).
///
/// This corresponds to the exact maximum possible power of 2 exponent for a
/// significand bounded by 0.5 ≤ x < 1 (i.e. the C definition). In other words,
/// all numbers representable by this type are strictly less than
/// 2^MAX_EXPONENT.
pub trait MaxExponent {
    /// The maximum base-2 exponent according to the C definition.
    const MAX_EXPONENT: i32;
}

impl_simple_trait_as_trait!(MaxExponent; [Object, NanminOrdered, NanmaxOrdered]; {
    const MAX_EXPONENT: i32 = <B as MaxExponent>::MAX_EXPONENT;

});

impl_simple_trait_as_inherent!(MaxExponent; [Object, NanminOrdered, NanmaxOrdered]; {
    /// The maximum base-2 exponent according to the C definition.
    pub const MAX_EXPONENT: i32 = <B as MaxExponent>::MAX_EXPONENT;

});

/// Minimum possible normal power of 10 exponent.
pub trait MinBase10Exponent {
    /// Minimum possible normal power of 10 exponent.
    const MIN_BASE_10_EXPONENT: i32;
}

impl_simple_trait_as_trait!(MinBase10Exponent; [Object, NanminOrdered, NanmaxOrdered]; {
    const MIN_BASE_10_EXPONENT: i32 = <B as MinBase10Exponent>::MIN_BASE_10_EXPONENT;

});

impl_simple_trait_as_inherent!(MinBase10Exponent; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Minimum possible normal power of 10 exponent.
    pub const MIN_BASE_10_EXPONENT: i32 = <B as MinBase10Exponent>::MIN_BASE_10_EXPONENT;

});

/// Maximum possible power of 10 exponent.
pub trait MaxBase10Exponent {
    /// Maximum possible power of 10 exponent.
    const MAX_BASE_10_EXPONENT: i32;
}

impl_simple_trait_as_trait!(MaxBase10Exponent; [Object, NanminOrdered, NanmaxOrdered]; {
    const MAX_BASE_10_EXPONENT: i32 = <B as MaxBase10Exponent>::MAX_BASE_10_EXPONENT;

});

impl_simple_trait_as_inherent!(MaxBase10Exponent; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Maximum possible power of 10 exponent.
    pub const MAX_BASE_10_EXPONENT: i32 = <B as MaxBase10Exponent>::MAX_BASE_10_EXPONENT;

});

/// Kit of all defined limits for a numeric type.
pub trait Limits: Bounds + Bits {}
impl<T: Bounds + Bits> Limits for T {}

/// The size of this type in bits.
pub trait Bits {
    /// The size of this type in bits.
    const BITS: u32;
}

impl_simple_trait_as_trait!(Bits; [Object, NanminOrdered, NanmaxOrdered]; {
    const BITS: u32 = <B as Bits>::BITS;

});

impl_simple_trait_as_inherent!(Bits; [Object, NanminOrdered, NanmaxOrdered]; {
    /// The size of this type in bits.
    pub const BITS: u32 = <B as Bits>::BITS;

});

/// Kit of all defined minimum and maximum value limits for a numeric type.
pub trait Bounds: FiniteBounds + ExtendedBounds + ExactIntegerBounds {}
impl<T: FiniteBounds + ExtendedBounds + ExactIntegerBounds> Bounds for T {}

/// Kit of the finite minimum and maximum values of a numeric type.
pub trait FiniteBounds: MinFinite + MaxFinite {}
impl<T: MinFinite + MaxFinite> FiniteBounds for T {}

/// Smallest finite value.
pub trait MinFinite {
    /// Smallest finite value.
    const MIN_FINITE: Self;
}

impl_simple_trait_as_trait!(MinFinite; [Object, NanminOrdered, NanmaxOrdered]; {
    const MIN_FINITE: Self = Self(<B as MinFinite>::MIN_FINITE);

});

impl_simple_trait_as_inherent!(MinFinite; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Smallest finite value.
    pub const MIN_FINITE: Self = Self(<B as MinFinite>::MIN_FINITE);

});

/// Largest finite value.
pub trait MaxFinite {
    /// Largest finite value.
    const MAX_FINITE: Self;
}

impl_simple_trait_as_trait!(MaxFinite; [Object, NanminOrdered, NanmaxOrdered]; {
    const MAX_FINITE: Self = Self(<B as MaxFinite>::MAX_FINITE);

});

impl_simple_trait_as_inherent!(MaxFinite; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Largest finite value.
    pub const MAX_FINITE: Self = Self(<B as MaxFinite>::MAX_FINITE);

});

/// Kit of the extended (i.e. also containing negative and positive
/// infinities) minimum and maximum values of a numeric type.
pub trait ExtendedBounds: MinExtended + MaxExtended {}
impl<T: MinExtended + MaxExtended> ExtendedBounds for T {}

/// Negative infinity if present in the type, otherwise smallest finite value.
pub trait MinExtended {
    /// Negative infinity if present in the type, otherwise smallest finite value.
    const MIN_EXTENDED: Self;
}

impl_simple_trait_as_trait!(MinExtended; [Object, NanminOrdered, NanmaxOrdered]; {
    const MIN_EXTENDED: Self = Self(<B as MinExtended>::MIN_EXTENDED);

});

impl_simple_trait_as_inherent!(MinExtended; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Negative infinity if present in the type, otherwise smallest finite value.
    pub const MIN_EXTENDED: Self = Self(<B as MinExtended>::MIN_EXTENDED);

});

/// Positive infinity if present in the type, otherwise greatest finite value.
pub trait MaxExtended {
    /// Positive infinity if present in the type, otherwise greatest finite value.
    const MAX_EXTENDED: Self;
}

impl_simple_trait_as_trait!(MaxExtended; [Object, NanminOrdered, NanmaxOrdered]; {
    const MAX_EXTENDED: Self = Self(<B as MaxExtended>::MAX_EXTENDED);

});

impl_simple_trait_as_inherent!(MaxExtended; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Positive infinity if present in the type, otherwise greatest finite value.
    pub const MAX_EXTENDED: Self = Self(<B as MaxExtended>::MAX_EXTENDED);

});

/// Kit of the minimum and maximum exact integer values of a numeric type.
pub trait ExactIntegerBounds: MinExactInteger + MaxExactInteger {}
impl<T: MinExactInteger + MaxExactInteger> ExactIntegerBounds for T {}

/// Minimum integer that can be represented exactly in this type, with no other
/// integer converting to the same value.
///
/// For an integer `x` which satisfies
/// `MIN_EXACT_INTEGER <= x <= MAX_EXACT_INTEGER`, there is a one-to-one mapping
/// between that integer and a value of this type. `MAX_EXACT_INTEGER + 1` also
/// converts losslessly, but `MAX_EXACT_INTEGER + 2` converts to the same value
/// as `MAX_EXACT_INTEGER + 1`, so there is not a one-to-one mapping.
///
/// For integer types this is the same as the type's minimum. For floating
/// point types this is equal to `1 - 2^MANTISSA_DIGITS` (that is,
/// `-MAX_EXACT_INTEGER`).
pub trait MinExactInteger {
    /// Minimum integer that can be represented exactly in this type, with no
    /// other integer converting to the same value.
    const MIN_EXACT_INTEGER: Self;
}

impl_simple_trait_as_trait!(MinExactInteger; [Object, NanminOrdered, NanmaxOrdered]; {
    const MIN_EXACT_INTEGER: Self = Self(<B as MinExactInteger>::MIN_EXACT_INTEGER);

});

impl_simple_trait_as_inherent!(MinExactInteger; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Minimum integer that can be represented exactly in this type, with no
    /// other integer converting to the same value.
    pub const MIN_EXACT_INTEGER: Self = Self(<B as MinExactInteger>::MIN_EXACT_INTEGER);

});

/// Maximum integer that can be represented exactly in this type, with no other
/// integer converting to the same value.
///
/// For an integer `x` which satisfies
/// `MIN_EXACT_INTEGER <= x <= MAX_EXACT_INTEGER`, there is a one-to-one mapping
/// between that integer and a value of this type. `MAX_EXACT_INTEGER + 1` also
/// converts losslessly, but `MAX_EXACT_INTEGER + 2` converts to the same value
/// as `MAX_EXACT_INTEGER + 1`, so there is not a one-to-one mapping.
///
/// For integer types this is the same as the type's maximum. For floating point
/// types this is equal to `2^MANTISSA_DIGITS - 1`.
pub trait MaxExactInteger {
    /// Maximum integer that can be represented exactly in this type, with no
    /// other integer converting to the same value.
    const MAX_EXACT_INTEGER: Self;
}

impl_simple_trait_as_trait!(MaxExactInteger; [Object, NanminOrdered, NanmaxOrdered]; {
    const MAX_EXACT_INTEGER: Self = Self(<B as MaxExactInteger>::MAX_EXACT_INTEGER);

});

impl_simple_trait_as_inherent!(MaxExactInteger; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Maximum integer that can be represented exactly in this type, with no
    /// other integer converting to the same value.
    pub const MAX_EXACT_INTEGER: Self = Self(<B as MaxExactInteger>::MAX_EXACT_INTEGER);

});

/// Kit of the minimum positive and maximum negative values of a numeric
/// type.
pub trait NearestsToAssocConstZero: MinPositive + MaxNegative {}
impl<T: MinPositive + MaxNegative> NearestsToAssocConstZero for T {}

/// The minimum positive value of a numeric type.
///
/// For integers, this is equal to 1. For floats, this is equal to
/// `2^(MIN_EXPONENT - 1)`.
pub trait MinPositive {
    /// The minimum positive value of a numeric type.
    const MIN_POSITIVE: Self;
}

impl_simple_trait_as_trait!(MinPositive; [Object, NanminOrdered, NanmaxOrdered]; {
    const MIN_POSITIVE: Self = Self(<B as MinPositive>::MIN_POSITIVE);

});

impl_simple_trait_as_inherent!(MinPositive; [Object, NanminOrdered, NanmaxOrdered]; {
    /// The minimum positive value of a numeric type.
    pub const MIN_POSITIVE: Self = Self(<B as MinPositive>::MIN_POSITIVE);

});

/// The maximum negative value of a numeric type.
///
/// For signed integers, this is equal to -1. For floats, this is equal to
/// `-2^(MIN_EXPONENT - 1)`. For unsigned types this trait is not implemented.
pub trait MaxNegative {
    /// The maximum negative value of a numeric type.
    const MAX_NEGATIVE: Self;
}

impl_simple_trait_as_trait!(MaxNegative; [Object, NanminOrdered, NanmaxOrdered]; {
    const MAX_NEGATIVE: Self = Self(<B as MaxNegative>::MAX_NEGATIVE);

});

impl_simple_trait_as_inherent!(MaxNegative; [Object, NanminOrdered, NanmaxOrdered]; {
    /// The maximum negative value of a numeric type.
    pub const MAX_NEGATIVE: Self = Self(<B as MaxNegative>::MAX_NEGATIVE);

});

/// Kit of the ratio-minimizing and -maximizing denominator values of a
/// numeric type.
pub trait ExtremizerDenoms: MinimizerDenom + MaximizerDenom {}
impl<T: MinimizerDenom + MaximizerDenom> ExtremizerDenoms for T {}

/// Denominator of the minimum possible ratio with numerator and denominator of
/// this type.
///
/// For unsigned types, this constant is equal to the type's finite maximum,
/// `MAX_FINITE`, as the minimum possible ratio is `MIN_POSITIVE / MAX_FINITE`.
///
/// For signed types, due to presence of negative values, this constant is
/// equal to the type's minimum positive value, `MIN_POSITIVE`, as the minimum
/// possible ratio is `MIN_FINITE / MIN_POSITIVE`.
pub trait MinimizerDenom {
    /// Denominator of the minimum possible ratio with numerator and denominator of
    /// this type.
    const MINIMIZER_DENOM: Self;
}

impl_simple_trait_as_trait!(MinimizerDenom; [Object, NanminOrdered, NanmaxOrdered]; {
    const MINIMIZER_DENOM: Self = Self(<B as MinimizerDenom>::MINIMIZER_DENOM);

});

impl_simple_trait_as_inherent!(MinimizerDenom; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Denominator of the minimum possible ratio with numerator and denominator of
    /// this type.
    pub const MINIMIZER_DENOM: Self = Self(<B as MinimizerDenom>::MINIMIZER_DENOM);

});

/// Denominator of the maximum possible ratio with numerator and denominator of
/// this type.
///
/// Equal to `MIN_POSITIVE`. This constant only exists for symmetry with
/// `MINIMIZER_DENOM`.
pub trait MaximizerDenom {
    /// Denominator of the maximum possible ratio with numerator and denominator
    /// of this type.
    const MAXIMIZER_DENOM: Self;
}

impl_simple_trait_as_trait!(MaximizerDenom; [Object, NanminOrdered, NanmaxOrdered]; {
    const MAXIMIZER_DENOM: Self = Self(<B as MaximizerDenom>::MAXIMIZER_DENOM);

});

impl_simple_trait_as_inherent!(MaximizerDenom; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Denominator of the maximum possible ratio with numerator and denominator
    /// of this type.
    pub const MAXIMIZER_DENOM: Self = Self(<B as MaximizerDenom>::MAXIMIZER_DENOM);

});

macro_rules! impl_limits_traits_for_int {
    ($ty:ty) => {
        impl_limits_traits_for_int!($ty, <$ty>::MIN, <$ty>::MAX, <$ty>::BITS, <$ty>::MAX);
    };
    ($ty:ty, $nonnegative_tests_mod:ident) => {
        impl_limits_traits_for_int!($ty);

        test_limits_traits_int_nonnegative!($ty, $nonnegative_tests_mod);
    };
    ($ty:ty, $max_negative:expr, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
        impl_limits_traits_for_int!(
            $ty,
            <$ty>::MIN,
            <$ty>::MAX,
            <$ty>::BITS,
            <$ty as crate::elem::AssocConstOne>::ONE
        );

        impl MaxNegative for $ty {
            const MAX_NEGATIVE: Self = $max_negative;
        }

        test_limits_traits_int_nonnegative!(
            $ty,
            <$ty>::MIN,
            <$ty>::MAX,
            <$ty as MinPositive>::MIN_POSITIVE,
            $nonnegative_tests_mod
        );
        test_limits_traits_int_negative!($ty, $negative_tests_mod);
    };
    ($ty:ty, $min:expr, $max:expr, $bits:expr, $nonnegative_tests_mod:ident) => {
        impl_limits_traits_for_int!($ty, $min, $max, $bits, $max);

        test_limits_traits_int_nonnegative!($ty, $min, $max, $max, $nonnegative_tests_mod);
    };
    ($ty:ty, $min:expr, $max:expr, $bits:expr, $minimizer_denom:expr) => {
        impl Bits for $ty {
            const BITS: u32 = $bits;
        }

        impl MinFinite for $ty {
            const MIN_FINITE: Self = $min;
        }

        impl MaxFinite for $ty {
            const MAX_FINITE: Self = $max;
        }

        impl MinExtended for $ty {
            const MIN_EXTENDED: Self = $min;
        }

        impl MaxExtended for $ty {
            const MAX_EXTENDED: Self = $max;
        }

        impl MinExactInteger for $ty {
            const MIN_EXACT_INTEGER: Self = $min;
        }

        impl MaxExactInteger for $ty {
            const MAX_EXACT_INTEGER: Self = $max;
        }

        impl MinPositive for $ty {
            const MIN_POSITIVE: Self = <Self as crate::elem::AssocConstOne>::ONE;
        }

        impl MinimizerDenom for $ty {
            const MINIMIZER_DENOM: Self = $minimizer_denom;
        }

        impl MaximizerDenom for $ty {
            const MAXIMIZER_DENOM: Self = <Self as MinPositive>::MIN_POSITIVE;
        }
    };
    (
        $ty:ty,
        $min:expr,
        $max:expr,
        $bits:expr,
        $max_negative:expr,
        $nonnegative_tests_mod:ident,
        $negative_tests_mod:ident
    ) => {
        impl_limits_traits_for_int!(
            $ty,
            $min,
            $max,
            $bits,
            <$ty as crate::elem::AssocConstOne>::ONE
        );

        impl MaxNegative for $ty {
            const MAX_NEGATIVE: Self = $max_negative;
        }

        test_limits_traits_int_nonnegative!(
            $ty,
            $min,
            $max,
            <$ty as MinPositive>::MIN_POSITIVE,
            $nonnegative_tests_mod
        );
        test_limits_traits_int_negative!($ty, $min, $max, $negative_tests_mod);
    };
}

macro_rules! test_limits_traits_int_nonnegative {
    ($ty:ty, $tests_mod:ident) => {
        test_limits_traits_int_nonnegative!($ty, <$ty>::MIN, <$ty>::MAX, <$ty>::MAX, $tests_mod);
    };
    ($ty:ty, $min:expr, $max:expr, $minimizer_denom:expr, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::limits::*;
            use crate::types::Object;

            #[test]
            fn test_limits() {
                assert_eq!(<$ty as MinFinite>::MIN_FINITE, $min);
                assert_eq!(<$ty as MinExtended>::MIN_EXTENDED, $min);
                assert_eq!(<$ty as MinExactInteger>::MIN_EXACT_INTEGER, $min);

                assert_eq!(<$ty as MaxFinite>::MAX_FINITE, $max);
                assert_eq!(<$ty as MaxExtended>::MAX_EXTENDED, $max);
                assert_eq!(<$ty as MaxExactInteger>::MAX_EXACT_INTEGER, $max);

                assert_eq!(
                    <$ty as MaxFinite>::MAX_FINITE,
                    <$ty as MaxExtended>::MAX_EXTENDED
                );
                assert_eq!(
                    <$ty as MaxFinite>::MAX_FINITE,
                    <$ty as MaxExactInteger>::MAX_EXACT_INTEGER
                );

                assert_eq!(
                    <$ty as MinPositive>::MIN_POSITIVE,
                    <$ty as crate::elem::AssocConstOne>::ONE
                );

                assert_eq!(<$ty as MinimizerDenom>::MINIMIZER_DENOM, $minimizer_denom);
                assert_eq!(
                    <$ty as MaximizerDenom>::MAXIMIZER_DENOM,
                    <$ty as MinPositive>::MIN_POSITIVE
                );

                assert_eq!(Object::<$ty>::BITS, <$ty as Bits>::BITS);
                assert_eq!(
                    Object::<$ty>::MIN_FINITE,
                    Object::new(<$ty as MinFinite>::MIN_FINITE)
                );
                assert_eq!(
                    Object::<$ty>::MAX_FINITE,
                    Object::new(<$ty as MaxFinite>::MAX_FINITE)
                );
                assert_eq!(
                    Object::<$ty>::MIN_EXTENDED,
                    Object::new(<$ty as MinExtended>::MIN_EXTENDED)
                );
                assert_eq!(
                    Object::<$ty>::MAX_EXTENDED,
                    Object::new(<$ty as MaxExtended>::MAX_EXTENDED)
                );
                assert_eq!(
                    Object::<$ty>::MIN_EXACT_INTEGER,
                    Object::new(<$ty as MinExactInteger>::MIN_EXACT_INTEGER)
                );
                assert_eq!(
                    Object::<$ty>::MAX_EXACT_INTEGER,
                    Object::new(<$ty as MaxExactInteger>::MAX_EXACT_INTEGER)
                );
                assert_eq!(
                    Object::<$ty>::MIN_POSITIVE,
                    Object::new(<$ty as MinPositive>::MIN_POSITIVE)
                );
                assert_eq!(
                    Object::<$ty>::MINIMIZER_DENOM,
                    Object::new(<$ty as MinimizerDenom>::MINIMIZER_DENOM)
                );
                assert_eq!(
                    Object::<$ty>::MAXIMIZER_DENOM,
                    Object::new(<$ty as MaximizerDenom>::MAXIMIZER_DENOM)
                );
            }
        }
    };
}

macro_rules! test_limits_traits_int_negative {
    ($ty:ty, $tests_mod:ident) => {
        test_limits_traits_int_negative!($ty, <$ty>::MIN, <$ty>::MAX, $tests_mod);
    };
    ($ty:ty, $min:expr, $max:expr, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::limits::*;
            use crate::types::Object;

            #[test]
            fn test_limits() {
                assert_eq!(<$ty as MinFinite>::MIN_FINITE, $min);
                assert_eq!(<$ty as MinExtended>::MIN_EXTENDED, $min);
                assert_eq!(<$ty as MinExactInteger>::MIN_EXACT_INTEGER, $min);

                assert_eq!(
                    <$ty as MinFinite>::MIN_FINITE,
                    <$ty as MinExtended>::MIN_EXTENDED
                );
                assert_eq!(
                    <$ty as MinFinite>::MIN_FINITE,
                    <$ty as MinExactInteger>::MIN_EXACT_INTEGER
                );

                assert!(<$ty as MinFinite>::MIN_FINITE < <$ty as MaxFinite>::MAX_FINITE);

                assert_eq!(
                    <$ty as MaxNegative>::MAX_NEGATIVE,
                    -<$ty as crate::elem::AssocConstOne>::ONE
                );

                assert_eq!(
                    Object::<$ty>::MAX_NEGATIVE,
                    Object::new(<$ty as MaxNegative>::MAX_NEGATIVE)
                );
            }
        }
    };
}

impl_limits_traits_for_int!(i8, -1, i8_nonnegative_tests, i8_negative_tests);
impl_limits_traits_for_int!(i16, -1, i16_nonnegative_tests, i16_negative_tests);
impl_limits_traits_for_int!(i32, -1, i32_nonnegative_tests, i32_negative_tests);
impl_limits_traits_for_int!(i64, -1, i64_nonnegative_tests, i64_negative_tests);
impl_limits_traits_for_int!(i128, -1, i128_nonnegative_tests, i128_negative_tests);
impl_limits_traits_for_int!(isize, -1, isize_nonnegative_tests, isize_negative_tests);

for_unsigned_ints!(impl_limits_traits_for_int);

impl_limits_traits_for_int!(
    Wrapping<i8>,
    Wrapping(i8::MIN),
    Wrapping(i8::MAX),
    i8::BITS,
    Wrapping(-1),
    wrapping_i8_nonnegative_tests,
    wrapping_i8_negative_tests
);
impl_limits_traits_for_int!(
    Wrapping<i16>,
    Wrapping(i16::MIN),
    Wrapping(i16::MAX),
    i16::BITS,
    Wrapping(-1),
    wrapping_i16_nonnegative_tests,
    wrapping_i16_negative_tests
);
impl_limits_traits_for_int!(
    Wrapping<i32>,
    Wrapping(i32::MIN),
    Wrapping(i32::MAX),
    i32::BITS,
    Wrapping(-1),
    wrapping_i32_nonnegative_tests,
    wrapping_i32_negative_tests
);
impl_limits_traits_for_int!(
    Wrapping<i64>,
    Wrapping(i64::MIN),
    Wrapping(i64::MAX),
    i64::BITS,
    Wrapping(-1),
    wrapping_i64_nonnegative_tests,
    wrapping_i64_negative_tests
);
impl_limits_traits_for_int!(
    Wrapping<i128>,
    Wrapping(i128::MIN),
    Wrapping(i128::MAX),
    i128::BITS,
    Wrapping(-1),
    wrapping_i128_nonnegative_tests,
    wrapping_i128_negative_tests
);
impl_limits_traits_for_int!(
    Wrapping<isize>,
    Wrapping(isize::MIN),
    Wrapping(isize::MAX),
    isize::BITS,
    Wrapping(-1),
    wrapping_isize_nonnegative_tests,
    wrapping_isize_negative_tests
);

impl_limits_traits_for_int!(
    Wrapping<u8>,
    Wrapping(u8::MIN),
    Wrapping(u8::MAX),
    u8::BITS,
    wrapping_u8_tests
);
impl_limits_traits_for_int!(
    Wrapping<u16>,
    Wrapping(u16::MIN),
    Wrapping(u16::MAX),
    u16::BITS,
    wrapping_u16_tests
);
impl_limits_traits_for_int!(
    Wrapping<u32>,
    Wrapping(u32::MIN),
    Wrapping(u32::MAX),
    u32::BITS,
    wrapping_u32_tests
);
impl_limits_traits_for_int!(
    Wrapping<u64>,
    Wrapping(u64::MIN),
    Wrapping(u64::MAX),
    u64::BITS,
    wrapping_u64_tests
);
impl_limits_traits_for_int!(
    Wrapping<u128>,
    Wrapping(u128::MIN),
    Wrapping(u128::MAX),
    u128::BITS,
    wrapping_u128_tests
);
impl_limits_traits_for_int!(
    Wrapping<usize>,
    Wrapping(usize::MIN),
    Wrapping(usize::MAX),
    usize::BITS,
    wrapping_usize_tests
);

impl_limits_traits_for_int!(
    Saturating<i8>,
    // `Saturating` already have `MIN`, `MAX`, `BITS` stabilized, so there's no
    // need to repeat them here. Unlike with `Wrapping`, which don't have these
    // in stable Rust yet.
    Saturating(-1),
    saturating_i8_nonnegative_tests,
    saturating_i8_negative_tests
);
impl_limits_traits_for_int!(
    Saturating<i16>,
    Saturating(-1),
    saturating_i16_nonnegative_tests,
    saturating_i16_negative_tests
);
impl_limits_traits_for_int!(
    Saturating<i32>,
    Saturating(-1),
    saturating_i32_nonnegative_tests,
    saturating_i32_negative_tests
);
impl_limits_traits_for_int!(
    Saturating<i64>,
    Saturating(-1),
    saturating_i64_nonnegative_tests,
    saturating_i64_negative_tests
);
impl_limits_traits_for_int!(
    Saturating<i128>,
    Saturating(-1),
    saturating_i128_nonnegative_tests,
    saturating_i128_negative_tests
);
impl_limits_traits_for_int!(
    Saturating<isize>,
    Saturating(-1),
    saturating_isize_nonnegative_tests,
    saturating_isize_negative_tests
);

for_saturating_unsigned_ints!(impl_limits_traits_for_int);

macro_rules! impl_limits_traits_for_float {
    ($ty:ty, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
        impl Bits for $ty {
            // `BITS` for floats hasn't been stabilized yet, so we calculate it
            // from `size_of`.
            const BITS: u32 = core::mem::size_of::<$ty>() as u32 * 8;
        }

        impl Digits for $ty {
            const DIGITS: u32 = <$ty>::DIGITS;
        }

        impl MantissaDigits for $ty {
            const MANTISSA_DIGITS: u32 = <$ty>::MANTISSA_DIGITS;
        }

        impl Epsilon for $ty {
            const EPSILON: Self = <$ty>::EPSILON;
        }

        impl MinExponent for $ty {
            const MIN_EXPONENT: i32 = <$ty>::MIN_EXP;
        }

        impl MaxExponent for $ty {
            const MAX_EXPONENT: i32 = <$ty>::MAX_EXP;
        }

        impl MinBase10Exponent for $ty {
            const MIN_BASE_10_EXPONENT: i32 = <$ty>::MIN_10_EXP;
        }

        impl MaxBase10Exponent for $ty {
            const MAX_BASE_10_EXPONENT: i32 = <$ty>::MAX_10_EXP;
        }

        impl MinFinite for $ty {
            const MIN_FINITE: Self = <$ty>::MIN;
        }

        impl MaxFinite for $ty {
            const MAX_FINITE: Self = <$ty>::MAX;
        }

        impl MinExtended for $ty {
            const MIN_EXTENDED: Self = <$ty>::NEG_INFINITY;
        }

        impl MaxExtended for $ty {
            const MAX_EXTENDED: Self = <$ty>::INFINITY;
        }

        impl MinExactInteger for $ty {
            const MIN_EXACT_INTEGER: Self = -<$ty as MaxExactInteger>::MAX_EXACT_INTEGER;
        }

        impl MaxExactInteger for $ty {
            const MAX_EXACT_INTEGER: Self =
                ((1i128 << (<$ty>::MANTISSA_DIGITS as u32)) - 1) as Self;
        }

        impl MinPositive for $ty {
            const MIN_POSITIVE: Self = <$ty>::MIN_POSITIVE;
        }

        impl MaxNegative for $ty {
            const MAX_NEGATIVE: Self = -<$ty>::MIN_POSITIVE;
        }

        impl MinimizerDenom for $ty {
            const MINIMIZER_DENOM: Self = <$ty>::MIN_POSITIVE;
        }

        impl MaximizerDenom for $ty {
            const MAXIMIZER_DENOM: Self = <$ty>::MIN_POSITIVE;
        }

        test_limits_traits_float_nonnegative!($ty, $nonnegative_tests_mod);
        test_limits_traits_float_negative!($ty, $negative_tests_mod);
    };
}

macro_rules! test_limits_traits_float_nonnegative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::limits::*;
            use crate::types::Object;

            #[test]
            fn test_limits() {
                // These constants are always non-negative, so they are only
                // tested in nonnegative tests, not in negative tests.
                assert_eq!(<$ty as Bits>::BITS, core::mem::size_of::<$ty>() as u32 * 8);
                assert_eq!(<$ty as Digits>::DIGITS, <$ty>::DIGITS);
                assert_eq!(
                    <$ty as MantissaDigits>::MANTISSA_DIGITS,
                    <$ty>::MANTISSA_DIGITS
                );
                assert_eq!(<$ty as Epsilon>::EPSILON, <$ty>::EPSILON);
                assert_eq!(<$ty as MinExponent>::MIN_EXPONENT, <$ty>::MIN_EXPONENT);
                assert_eq!(<$ty as MaxExponent>::MAX_EXPONENT, <$ty>::MAX_EXPONENT);
                assert_eq!(
                    <$ty as MinBase10Exponent>::MIN_BASE_10_EXPONENT,
                    <$ty>::MIN_BASE_10_EXPONENT
                );
                assert_eq!(
                    <$ty as MaxBase10Exponent>::MAX_BASE_10_EXPONENT,
                    <$ty>::MAX_BASE_10_EXPONENT
                );

                // The below constants can be negative.

                assert_eq!(<$ty as MaxFinite>::MAX_FINITE, <$ty>::MAX);
                assert_eq!(<$ty as MaxExtended>::MAX_EXTENDED, <$ty>::INFINITY);
                assert_eq!(
                    <$ty as MaxExactInteger>::MAX_EXACT_INTEGER,
                    ((1i128 << (<$ty>::MANTISSA_DIGITS as u32)) - 1) as $ty
                );

                assert!(<$ty as MaxFinite>::MAX_FINITE.is_finite());
                assert!(<$ty as MaxExtended>::MAX_EXTENDED.is_infinite());
                assert!(<$ty as MaxExactInteger>::MAX_EXACT_INTEGER.is_finite());

                assert!(<$ty as MaxExtended>::MAX_EXTENDED > <$ty as MaxFinite>::MAX_FINITE);
                assert!(
                    <$ty as MaxExactInteger>::MAX_EXACT_INTEGER < <$ty as MaxFinite>::MAX_FINITE
                );

                assert_eq!(<$ty as MinPositive>::MIN_POSITIVE, <$ty>::MIN_POSITIVE);

                assert_eq!(
                    <$ty as MinimizerDenom>::MINIMIZER_DENOM,
                    <$ty>::MIN_POSITIVE
                );
                assert_eq!(
                    <$ty as MaximizerDenom>::MAXIMIZER_DENOM,
                    <$ty>::MIN_POSITIVE
                );

                assert_eq!(Object::<$ty>::BITS, <$ty as Bits>::BITS);
                assert_eq!(Object::<$ty>::DIGITS, <$ty as Digits>::DIGITS);
                assert_eq!(
                    Object::<$ty>::MANTISSA_DIGITS,
                    <$ty as MantissaDigits>::MANTISSA_DIGITS
                );
                assert_eq!(
                    Object::<$ty>::EPSILON,
                    Object::new(<$ty as Epsilon>::EPSILON)
                );
                assert_eq!(
                    Object::<$ty>::MIN_EXPONENT,
                    <$ty as MinExponent>::MIN_EXPONENT
                );
                assert_eq!(
                    Object::<$ty>::MAX_EXPONENT,
                    <$ty as MaxExponent>::MAX_EXPONENT
                );
                assert_eq!(
                    Object::<$ty>::MIN_BASE_10_EXPONENT,
                    <$ty as MinBase10Exponent>::MIN_BASE_10_EXPONENT
                );
                assert_eq!(
                    Object::<$ty>::MAX_BASE_10_EXPONENT,
                    <$ty as MaxBase10Exponent>::MAX_BASE_10_EXPONENT
                );
                assert_eq!(
                    Object::<$ty>::MAX_FINITE,
                    Object::new(<$ty as MaxFinite>::MAX_FINITE)
                );
                assert_eq!(
                    Object::<$ty>::MAX_EXTENDED,
                    Object::new(<$ty as MaxExtended>::MAX_EXTENDED)
                );
                assert_eq!(
                    Object::<$ty>::MAX_EXACT_INTEGER,
                    Object::new(<$ty as MaxExactInteger>::MAX_EXACT_INTEGER)
                );
                assert_eq!(
                    Object::<$ty>::MIN_POSITIVE,
                    Object::new(<$ty as MinPositive>::MIN_POSITIVE)
                );
                assert_eq!(
                    Object::<$ty>::MINIMIZER_DENOM,
                    Object::new(<$ty as MinimizerDenom>::MINIMIZER_DENOM)
                );
                assert_eq!(
                    Object::<$ty>::MAXIMIZER_DENOM,
                    Object::new(<$ty as MaximizerDenom>::MAXIMIZER_DENOM)
                );
            }

            #[test]
            fn test_exact_integer() {
                let max = <$ty as MaxExactInteger>::MAX_EXACT_INTEGER;
                let max_int = max as i128;

                // Let's check the identities described in `f32`/`f64`'s
                // `MAX_EXACT_INTEGER` doc comment.

                assert_eq!(max_int, max_int as $ty as i128);
                assert_eq!(max_int + 1, (max_int + 1) as $ty as i128);
                assert_ne!(max_int + 2, (max_int + 2) as $ty as i128);

                assert_eq!((max_int + 1) as $ty, (max_int + 2) as $ty);
            }
        }
    };
}

macro_rules! test_limits_traits_float_negative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::limits::*;
            use crate::types::Object;

            #[test]
            fn test_limits() {
                assert_eq!(<$ty as MinFinite>::MIN_FINITE, <$ty>::MIN);
                assert_eq!(<$ty as MinExtended>::MIN_EXTENDED, <$ty>::NEG_INFINITY);
                assert_eq!(
                    <$ty as MinExactInteger>::MIN_EXACT_INTEGER,
                    -<$ty as MaxExactInteger>::MAX_EXACT_INTEGER
                );

                assert!(<$ty as MinFinite>::MIN_FINITE.is_finite());
                assert!(<$ty as MinExtended>::MIN_EXTENDED.is_infinite());
                assert!(<$ty as MinExactInteger>::MIN_EXACT_INTEGER.is_finite());

                assert!(<$ty as MinExtended>::MIN_EXTENDED < <$ty as MinFinite>::MIN_FINITE);
                assert!(
                    <$ty as MinExactInteger>::MIN_EXACT_INTEGER > <$ty as MinFinite>::MIN_FINITE
                );

                assert_eq!(<$ty as MaxNegative>::MAX_NEGATIVE, -<$ty>::MIN_POSITIVE);

                assert_eq!(
                    Object::<$ty>::MIN_FINITE,
                    Object::new(<$ty as MinFinite>::MIN_FINITE)
                );
                assert_eq!(
                    Object::<$ty>::MIN_EXTENDED,
                    Object::new(<$ty as MinExtended>::MIN_EXTENDED)
                );
                assert_eq!(
                    Object::<$ty>::MIN_EXACT_INTEGER,
                    Object::new(<$ty as MinExactInteger>::MIN_EXACT_INTEGER)
                );
                assert_eq!(
                    Object::<$ty>::MAX_NEGATIVE,
                    Object::new(<$ty as MaxNegative>::MAX_NEGATIVE)
                );
            }

            #[test]
            fn test_exact_integer() {
                let min = <$ty as MinExactInteger>::MIN_EXACT_INTEGER;
                let min_int = min as i128;

                // Let's check the identities described in `f32`/`f64`'s
                // `MIN_EXACT_INTEGER` doc comment.

                assert_eq!(min_int, min_int as $ty as i128);
                assert_eq!(min_int - 1, (min_int - 1) as $ty as i128);
                assert_ne!(min_int - 2, (min_int - 2) as $ty as i128);

                assert_eq!((min_int - 1) as $ty, (min_int - 2) as $ty);
            }
        }
    };
}

impl_limits_traits_for_float!(f32, f32_nonnegative_tests, f32_negative_tests);
impl_limits_traits_for_float!(f64, f64_nonnegative_tests, f64_negative_tests);

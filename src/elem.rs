// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Distinguished elements such as zero, one, NaN, infinities.

use core::num::{Saturating, Wrapping};

use crate::types::{NanmaxOrdered, NanminOrdered, Object};

/// Defines a distinguished `0` value.
///
/// This is usually the additive identity, but it does not have to be so. It
/// may also merely be the absorbing element (absorber) of multiplication, as
/// it commonly is in definitions of absorption magmas and absorption monoids,
/// or an element that maps to the classical real zero, as it sometimes is in
/// descriptions of tropical semirings.
pub trait Zero: AssocConstZero + ZeroFns {}
impl<T: AssocConstZero + ZeroFns> Zero for T {}

/// Defines a distinguished `0` value as an associated constant.
pub trait AssocConstZero {
    /// The type of the distinguished `0` value.
    type Value;

    /// A distinguished `0` value.
    const ZERO: Self::Value;
}

impl_simple_trait_as_trait!(AssocConstZero, (AssocConstZero<Value = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Value = Self;

    const ZERO: Self::Value = Self(B::ZERO);

});

impl_simple_trait_as_inherent!((AssocConstZero<Value = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// A distinguished `0` value.
    pub const ZERO: Self = Self(B::ZERO);

});

/// Functions defining a distinguished `0` value.
pub trait ZeroFns: FnZero + IsZero {}
impl<T: FnZero + IsZero> ZeroFns for T {}

/// Returns a distinguished `0` value.
pub trait FnZero {
    /// Returns a distinguished `0` value.
    fn zero() -> Self;
}

impl_simple_trait_as_trait!(FnZero; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn zero() -> Self {
        Self(B::zero())
    }

});

impl_simple_trait_as_inherent!(FnZero; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns a distinguished `0` value.
    #[inline(always)]
    pub fn zero() -> Self {
        Self(B::zero())
    }

});

/// Returns `true` if `self` is zero and `false` otherwise.
pub trait IsZero {
    /// Returns `true` if `self` is zero and `false` otherwise.
    fn is_zero(self) -> bool;
}

impl_simple_trait_as_trait!(IsZero; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn is_zero(self) -> bool {
        <B as IsZero>::is_zero(self.0)
    }

});

impl_simple_trait_as_inherent!(IsZero; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns `true` if `self` is zero and `false` otherwise.
    #[inline(always)]
    pub fn is_zero(self) -> bool {
        <B as IsZero>::is_zero(self.0)
    }

});

/// Defines a distinguished `1` value.
///
/// This is usually the multiplicative identity, but it does not have to be
/// so. It may also merely be the generating element (generator) of addition,
/// or an element that maps to the classical real one, as it sometimes is in
/// descriptions of tropical semirings.
pub trait One: AssocConstOne + OneFns {}
impl<T: AssocConstOne + OneFns> One for T {}

/// Defines a distinguished `1` value as an associated constant.
pub trait AssocConstOne {
    /// The type of the distinguished `1` value.
    type Value;

    /// A distinguished `1` value.
    const ONE: Self::Value;
}

impl_simple_trait_as_trait!(AssocConstOne, (AssocConstOne<Value = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Value = Self;

    const ONE: Self::Value = Self(B::ONE);

});

impl_simple_trait_as_inherent!((AssocConstOne<Value = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// A distinguished `1` value.
    pub const ONE: Self = Self(B::ONE);

});

/// Functions defining a distinguished `1` value.
pub trait OneFns: FnOne + IsOne {}
impl<T: FnOne + IsOne> OneFns for T {}

/// Returns a distinguished `1` value.
pub trait FnOne {
    /// Returns a distinguished `1` value.
    fn one() -> Self;
}

impl_simple_trait_as_trait!(FnOne; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn one() -> Self {
        Self(B::one())
    }

});

impl_simple_trait_as_inherent!(FnOne; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns a distinguished `1` value.
    #[inline(always)]
    pub fn one() -> Self {
        Self(B::one())
    }

});

/// Returns `true` if `self` is one and `false` otherwise.
pub trait IsOne {
    /// Returns `true` if `self` is one and `false` otherwise.
    fn is_one(self) -> bool;
}

impl_simple_trait_as_trait!(IsOne; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn is_one(self) -> bool {
        <B as IsOne>::is_one(self.0)
    }

});

impl_simple_trait_as_inherent!(IsOne; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns `true` if `self` is one and `false` otherwise.
    #[inline(always)]
    pub fn is_one(self) -> bool {
        <B as IsOne>::is_one(self.0)
    }

});

/// Negative infinity (-∞).
///
/// This is an infinity going in the negative direction. This trait is not for
/// a directionless infinity, such as the one present in Riemann sphere and in
/// projectively extended reals.
pub trait MinusInfinity: AssocConstMinusInfinity + MinusInfinityFns {}
impl<T: AssocConstMinusInfinity + MinusInfinityFns> MinusInfinity for T {}

/// Negative infinity (-∞) as an associated constant.
pub trait AssocConstMinusInfinity {
    /// The type of the negative infinity value.
    type Value;

    /// Negative infinity (-∞).
    const MINUS_INFINITY: Self::Value;
}

impl_simple_trait_as_trait!(AssocConstMinusInfinity, (AssocConstMinusInfinity<Value = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Value = Self;

    const MINUS_INFINITY: Self::Value = Self(B::MINUS_INFINITY);

});

impl_simple_trait_as_inherent!((AssocConstMinusInfinity<Value = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Negative infinity (-∞).
    pub const MINUS_INFINITY: Self = Self(B::MINUS_INFINITY);

});

/// Functions defining negative infinity (-∞).
pub trait MinusInfinityFns: FnMinusInfinity + IsMinusInfinity {}
impl<T: FnMinusInfinity + IsMinusInfinity> MinusInfinityFns for T {}

/// Returns negative infinity (-∞).
pub trait FnMinusInfinity {
    /// Returns negative infinity (-∞).
    fn minus_infinity() -> Self;
}

impl_simple_trait_as_trait!(FnMinusInfinity; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn minus_infinity() -> Self {
        Self(B::minus_infinity())
    }

});

impl_simple_trait_as_inherent!(FnMinusInfinity; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns negative infinity (-∞).
    #[inline(always)]
    pub fn minus_infinity() -> Self {
        Self(B::minus_infinity())
    }

});

/// Returns `true` if `self` is negative infinity and `false` otherwise.
pub trait IsMinusInfinity {
    /// Returns `true` if `self` is negative infinity and `false` otherwise.
    fn is_minus_infinity(self) -> bool;
}

impl_simple_trait_as_trait!(IsMinusInfinity; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn is_minus_infinity(self) -> bool {
        <B as IsMinusInfinity>::is_minus_infinity(self.0)
    }

});

impl_simple_trait_as_inherent!(IsMinusInfinity; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns `true` if `self` is negative infinity and `false` otherwise.
    #[inline(always)]
    pub fn is_minus_infinity(self) -> bool {
        <B as IsMinusInfinity>::is_minus_infinity(self.0)
    }

});

/// Positive infinity (+∞).
///
/// This is an infinity going in the positive direction. This trait is not
/// for a directionless infinity, such as the one present in Riemann sphere and in
/// projectively extended reals.
pub trait PlusInfinity: AssocConstPlusInfinity + PlusInfinityFns {}
impl<T: AssocConstPlusInfinity + PlusInfinityFns> PlusInfinity for T {}

/// Positive infinity (+∞) as an associated constant.
pub trait AssocConstPlusInfinity {
    /// The type of the positive infinity value.
    type Value;

    /// Positive infinity (+∞).
    const PLUS_INFINITY: Self::Value;
}

impl_simple_trait_as_trait!(AssocConstPlusInfinity, (AssocConstPlusInfinity<Value = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Value = Self;

    const PLUS_INFINITY: Self::Value = Self(B::PLUS_INFINITY);

});

impl_simple_trait_as_inherent!((AssocConstPlusInfinity<Value = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Positive infinity (+∞).
    pub const PLUS_INFINITY: Self = Self(B::PLUS_INFINITY);

});

/// Functions defining positive infinity (+∞).
pub trait PlusInfinityFns: FnPlusInfinity + IsPlusInfinity {}
impl<T: FnPlusInfinity + IsPlusInfinity> PlusInfinityFns for T {}

/// Returns positive infinity (+∞).
pub trait FnPlusInfinity {
    /// Returns positive infinity (+∞).
    fn plus_infinity() -> Self;
}

impl_simple_trait_as_trait!(FnPlusInfinity; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn plus_infinity() -> Self {
        Self(B::plus_infinity())
    }

});

impl_simple_trait_as_inherent!(FnPlusInfinity; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns positive infinity (+∞).
    #[inline(always)]
    pub fn plus_infinity() -> Self {
        Self(B::plus_infinity())
    }

});

/// Returns `true` if `self` is positive infinity and `false` otherwise.
pub trait IsPlusInfinity {
    /// Returns `true` if `self` is positive infinity and `false` otherwise.
    fn is_plus_infinity(self) -> bool;
}

impl_simple_trait_as_trait!(IsPlusInfinity; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn is_plus_infinity(self) -> bool {
        <B as IsPlusInfinity>::is_plus_infinity(self.0)
    }

});

impl_simple_trait_as_inherent!(IsPlusInfinity; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns `true` if `self` is positive infinity and `false` otherwise.
    #[inline(always)]
    pub fn is_plus_infinity(self) -> bool {
        <B as IsPlusInfinity>::is_plus_infinity(self.0)
    }

});

/// Not a Number (NaN) value.
pub trait Nan: AssocConstNan + NanFns {}
impl<T: AssocConstNan + NanFns> Nan for T {}

/// Not a Number (NaN) value for as an associated constant.
pub trait AssocConstNan {
    /// The type of the NaN value.
    type Value;

    /// Not a Number (NaN) value for as an associated constant.
    const NAN: Self::Value;
}

impl_simple_trait_as_trait!(AssocConstNan, (AssocConstNan<Value = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Value = Self;

    const NAN: Self::Value = Self(B::NAN);

});

impl_simple_trait_as_inherent!((AssocConstNan<Value = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Not a Number (NaN) value for as an associated constant.
    pub const NAN: Self = Self(B::NAN);

});

/// Functions defining a Not a Number (NaN) value.
pub trait NanFns: FnNan + IsNan {}
impl<T: FnNan + IsNan> NanFns for T {}

/// Not a Number (NaN) value.
pub trait FnNan {
    /// Not a Number (NaN) value.
    fn nan() -> Self;
}

impl_simple_trait_as_trait!(FnNan; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn nan() -> Self {
        Self(B::nan())
    }

});

impl_simple_trait_as_inherent!(FnNan; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Not a Number (NaN) value.
    #[inline(always)]
    pub fn nan() -> Self {
        Self(B::nan())
    }

});

/// Returns `true` if `self` is NaN and `false` otherwise.
///
/// Types that don't have NaN values can implement this trait, always just
/// returning false.
pub trait IsNan {
    /// Returns `true` if `self` is NaN and `false` otherwise.
    fn is_nan(self) -> bool;
}

impl_simple_trait_as_trait!(IsNan; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn is_nan(self) -> bool {
        <B as IsNan>::is_nan(self.0)
    }

});

impl_simple_trait_as_inherent!(IsNan; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns `true` if `self` is NaN and `false` otherwise.
    #[inline(always)]
    pub fn is_nan(self) -> bool {
        <B as IsNan>::is_nan(self.0)
    }

});

macro_rules! impl_elem_traits_for_int {
    ($ty:ty) => {
        impl_elem_traits_for_int!($ty, 0, 1);
    };
    ($ty:ty, $nonnegative_tests_mod:ident) => {
        impl_elem_traits_for_int!($ty);

        test_elem_traits_nonnegative!($ty, $nonnegative_tests_mod);
    };
    ($ty:ty, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
        impl_elem_traits_for_int!($ty, $nonnegative_tests_mod);

        test_elem_traits_negative!($ty, $negative_tests_mod);
    };
    ($ty:ty, $zero:expr, $one:expr) => {
        impl AssocConstZero for $ty {
            type Value = Self;

            const ZERO: Self::Value = $zero;
        }

        impl FnZero for $ty {
            #[inline]
            fn zero() -> Self {
                $zero
            }
        }

        impl AssocConstOne for $ty {
            type Value = Self;

            const ONE: Self::Value = $one;
        }

        impl FnOne for $ty {
            #[inline]
            fn one() -> Self {
                $one
            }
        }

        // Ints can implement `IsNan`, they just always return false.
        impl IsNan for $ty {
            #[inline]
            fn is_nan(self) -> bool {
                false
            }
        }

        impl IsMinusInfinity for $ty {
            #[inline]
            fn is_minus_infinity(self) -> bool {
                false
            }
        }

        impl IsPlusInfinity for $ty {
            #[inline]
            fn is_plus_infinity(self) -> bool {
                false
            }
        }

        // No implementations of NaN, +infinity, -infinity, obviously, since
        // these values don't exist for ints.
    };
    ($ty:ty, $zero:expr, $one:expr, $nonnegative_tests_mod:ident) => {
        impl_elem_traits_for_int!($ty, $zero, $one);

        test_elem_traits_nonnegative!($ty, $nonnegative_tests_mod);
    };
    ($ty:ty, $zero:expr, $one:expr, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
        impl_elem_traits_for_int!($ty, $zero, $one, $nonnegative_tests_mod);

        test_elem_traits_negative!($ty, $negative_tests_mod);
    };
}

macro_rules! test_elem_traits_nonnegative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::elem::*;

            // TODO: Perhaps test `NAN`, `PLUS_INFINITY`, `MINUS_INFINITY`
            // somehow.

            #[test]
            fn test_zero_one() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;

                assert_eq!(<$ty as FnZero>::zero(), zero);
                assert_eq!(<$ty as FnOne>::one(), one);

                assert_eq!(one - one, zero);
                assert_eq!(one + zero, one);
                assert_eq!(zero + one, one);
                assert_eq!(zero + zero, zero);
                assert_eq!(one * zero, zero);
                assert_eq!(zero * one, zero);
                assert_eq!(one * one, one);
            }

            #[test]
            fn test_is_nan() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;

                assert!(!IsNan::is_nan(zero));
                assert!(!IsNan::is_nan(one));
            }
        }
    };
}

macro_rules! test_elem_traits_negative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::elem::*;

            #[test]
            fn test_zero_one() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;

                assert_eq!(-zero, zero);
                assert_eq!(-(-one), one);
                assert_eq!(-one + one, zero);
                assert_eq!(one + (-one), zero);
                assert_eq!(one - (-one), one + one);
            }
        }
    };
}

for_signed_ints!(impl_elem_traits_for_int);

for_unsigned_ints!(impl_elem_traits_for_int);

impl_elem_traits_for_int!(
    Wrapping<i8>,
    Wrapping(0),
    Wrapping(1),
    wrapping_i8_nonnegative_tests,
    wrapping_i8_negative_tests
);
impl_elem_traits_for_int!(
    Wrapping<i16>,
    Wrapping(0),
    Wrapping(1),
    wrapping_i16_nonnegative_tests,
    wrapping_i16_negative_tests
);
impl_elem_traits_for_int!(
    Wrapping<i32>,
    Wrapping(0),
    Wrapping(1),
    wrapping_i32_nonnegative_tests,
    wrapping_i32_negative_tests
);
impl_elem_traits_for_int!(
    Wrapping<i64>,
    Wrapping(0),
    Wrapping(1),
    wrapping_i64_nonnegative_tests,
    wrapping_i64_negative_tests
);
impl_elem_traits_for_int!(
    Wrapping<i128>,
    Wrapping(0),
    Wrapping(1),
    wrapping_i128_nonnegative_tests,
    wrapping_i128_negative_tests
);
impl_elem_traits_for_int!(
    Wrapping<isize>,
    Wrapping(0),
    Wrapping(1),
    wrapping_isize_nonnegative_tests,
    wrapping_isize_negative_tests
);

impl_elem_traits_for_int!(Wrapping<u8>, Wrapping(0), Wrapping(1), wrapping_u8_tests);
impl_elem_traits_for_int!(Wrapping<u16>, Wrapping(0), Wrapping(1), wrapping_u16_tests);
impl_elem_traits_for_int!(Wrapping<u32>, Wrapping(0), Wrapping(1), wrapping_u32_tests);
impl_elem_traits_for_int!(Wrapping<u64>, Wrapping(0), Wrapping(1), wrapping_u64_tests);
impl_elem_traits_for_int!(
    Wrapping<u128>,
    Wrapping(0),
    Wrapping(1),
    wrapping_u128_tests
);
impl_elem_traits_for_int!(
    Wrapping<usize>,
    Wrapping(0),
    Wrapping(1),
    wrapping_usize_tests
);

impl_elem_traits_for_int!(
    Saturating<i8>,
    Saturating(0),
    Saturating(1),
    saturating_i8_nonnegative_tests,
    saturating_i8_negative_tests
);
impl_elem_traits_for_int!(
    Saturating<i16>,
    Saturating(0),
    Saturating(1),
    saturating_i16_nonnegative_tests,
    saturating_i16_negative_tests
);
impl_elem_traits_for_int!(
    Saturating<i32>,
    Saturating(0),
    Saturating(1),
    saturating_i32_nonnegative_tests,
    saturating_i32_negative_tests
);
impl_elem_traits_for_int!(
    Saturating<i64>,
    Saturating(0),
    Saturating(1),
    saturating_i64_nonnegative_tests,
    saturating_i64_negative_tests
);
impl_elem_traits_for_int!(
    Saturating<i128>,
    Saturating(0),
    Saturating(1),
    saturating_i128_nonnegative_tests,
    saturating_i128_negative_tests
);
impl_elem_traits_for_int!(
    Saturating<isize>,
    Saturating(0),
    Saturating(1),
    saturating_isize_nonnegative_tests,
    saturating_isize_negative_tests
);

impl_elem_traits_for_int!(
    Saturating<u8>,
    Saturating(0),
    Saturating(1),
    saturating_u8_tests
);
impl_elem_traits_for_int!(
    Saturating<u16>,
    Saturating(0),
    Saturating(1),
    saturating_u16_tests
);
impl_elem_traits_for_int!(
    Saturating<u32>,
    Saturating(0),
    Saturating(1),
    saturating_u32_tests
);
impl_elem_traits_for_int!(
    Saturating<u64>,
    Saturating(0),
    Saturating(1),
    saturating_u64_tests
);
impl_elem_traits_for_int!(
    Saturating<u128>,
    Saturating(0),
    Saturating(1),
    saturating_u128_tests
);
impl_elem_traits_for_int!(
    Saturating<usize>,
    Saturating(0),
    Saturating(1),
    saturating_usize_tests
);

macro_rules! impl_elem_traits_for_float {
    ($ty:ty, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
        impl FnZero for $ty {
            #[inline]
            fn zero() -> Self {
                0.0
            }
        }

        impl AssocConstZero for $ty {
            type Value = Self;

            const ZERO: Self::Value = 0.0;
        }

        impl FnOne for $ty {
            #[inline]
            fn one() -> Self {
                1.0
            }
        }

        impl AssocConstOne for $ty {
            type Value = Self;

            const ONE: Self::Value = 1.0;
        }

        impl AssocConstMinusInfinity for $ty {
            type Value = Self;

            const MINUS_INFINITY: Self::Value = <$ty>::NEG_INFINITY;
        }

        impl FnMinusInfinity for $ty {
            #[inline]
            fn minus_infinity() -> Self {
                <$ty>::NEG_INFINITY
            }
        }

        impl IsMinusInfinity for $ty {
            #[inline]
            fn is_minus_infinity(self) -> bool {
                self.is_infinite() && self.is_sign_negative()
            }
        }

        impl AssocConstPlusInfinity for $ty {
            type Value = Self;

            const PLUS_INFINITY: Self::Value = <$ty>::INFINITY;
        }

        impl FnPlusInfinity for $ty {
            #[inline]
            fn plus_infinity() -> Self {
                <$ty>::INFINITY
            }
        }

        impl IsPlusInfinity for $ty {
            #[inline]
            fn is_plus_infinity(self) -> bool {
                self.is_infinite() && self.is_sign_positive()
            }
        }

        impl FnNan for $ty {
            #[inline]
            fn nan() -> Self {
                <$ty>::NAN
            }
        }

        impl AssocConstNan for $ty {
            type Value = Self;

            const NAN: Self::Value = <$ty>::NAN;
        }

        impl IsNan for $ty {
            #[inline]
            fn is_nan(self) -> bool {
                <$ty>::is_nan(self)
            }
        }

        test_elem_traits_nonnegative!($ty, $nonnegative_tests_mod);
        test_elem_traits_negative!($ty, $negative_tests_mod);
    };
}

impl_elem_traits_for_float!(f32, f32_nonnegative_tests, f32_negative_tests);
impl_elem_traits_for_float!(f64, f64_nonnegative_tests, f64_negative_tests);

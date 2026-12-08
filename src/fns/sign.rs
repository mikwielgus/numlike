// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

pub use crate::elem::{IsOne, IsZero};

use crate::types::{NanmaxOrdered, NanminOrdered, Object};

/// Bundle trait of sign-related functions.
pub trait SignFns: IsPositive + IsNegative + IsZero + Sgn + Abs {}
impl<T: IsPositive + IsNegative + IsZero + Sgn + Abs> SignFns for T {}

/// Returns `true` if `self` is positive and `false` otherwise.
pub trait IsPositive {
    /// Returns `true` if `self` is positive and `false` otherwise.
    fn is_positive(self) -> bool;
}

impl_simple_trait_as_trait!(IsPositive; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn is_positive(self) -> bool {
        <B as IsPositive>::is_positive(self.0)
    }

});

impl_simple_trait_as_inherent!(IsPositive; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns `true` if `self` is positive and `false` otherwise.
    #[inline(always)]
    pub fn is_positive(self) -> bool {
        <B as IsPositive>::is_positive(self.0)
    }

});

/// Returns `true` if `self` is negative and `false` otherwise.
pub trait IsNegative {
    /// Returns `true` if `self` is negative and `false` otherwise.
    fn is_negative(self) -> bool;
}

impl_simple_trait_as_trait!(IsNegative; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn is_negative(self) -> bool {
        <B as IsNegative>::is_negative(self.0)
    }

});

impl_simple_trait_as_inherent!(IsNegative; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns `true` if `self` is negative and `false` otherwise.
    #[inline(always)]
    pub fn is_negative(self) -> bool {
        <B as IsNegative>::is_negative(self.0)
    }

});

/// Returns a number representing sign of `self`.
///
///  - `0` if the number is zero
///  - `1` if the number is positive
///  - `-1` if the number is negative
pub trait Sgn {
    /// The resulting type after evaluating the function.
    type Output;

    /// Returns a number representing sign of `self`.
    fn sgn(self) -> Self::Output;
}

impl_simple_trait_as_trait!(Sgn, (Sgn<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn sgn(self) -> Self::Output {
        Self(<B as Sgn>::sgn(self.0))
    }

});

impl_simple_trait_as_inherent!((Sgn<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns a number representing sign of `self`.
    #[inline(always)]
    pub fn sgn(self) -> Self {
        Self(<B as Sgn>::sgn(self.0))
    }

});

/// Computes the absolute value of `self`.
///
/// # Overflow behavior
///
/// The absolute value of the minimum value of a signed integer type cannot
/// be represented as that same type, and attempting to calculate it will
/// cause an overflow. This means that code in debug mode will trigger a
/// panic on this case and optimized code will return the minimum value
/// without a panic.
pub trait Abs {
    /// The resulting type after evaluating the function.
    type Output;

    /// Computes the absolute value of `self`.
    fn abs(self) -> Self::Output;
}

impl_simple_trait_as_trait!(Abs, (Abs<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn abs(self) -> Self::Output {
        Self(<B as Abs>::abs(self.0))
    }

});

impl_simple_trait_as_inherent!((Abs<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Computes the absolute value of `self`.
    #[inline(always)]
    pub fn abs(self) -> Self {
        Self(<B as Abs>::abs(self.0))
    }

});

/// Checked absolute value. Computes `self.abs()`, returning `None` if
/// `self` is the minimum value of a signed integer type.
pub trait CheckedAbs {
    /// The resulting type after evaluating the function.
    type Output;

    /// Checked absolute value. Computes `self.abs()`, returning `None` if
    /// `self` is the minimum value of a signed integer type.
    fn checked_abs(self) -> Option<Self::Output>;
}

impl_simple_trait_as_trait!(CheckedAbs, (CheckedAbs<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn checked_abs(self) -> Option<Self::Output> {
        <B as CheckedAbs>::checked_abs(self.0).map(|x| Self(x))
    }

});

impl_simple_trait_as_inherent!((CheckedAbs<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Checked absolute value. Computes `self.abs()`, returning `None` if
    /// `self` is the minimum value of a signed integer type.
    #[inline(always)]
    pub fn checked_abs(self) -> Option<Self> {
        <B as CheckedAbs>::checked_abs(self.0).map(|x| Self(x))
    }

});

macro_rules! impl_sign_traits_for_unsigned_int {
    ($ty:ty, $tests_mod:ident) => {
        impl IsPositive for $ty {
            #[inline]
            fn is_positive(self) -> bool {
                self > 0
            }
        }

        impl IsNegative for $ty {
            #[inline]
            fn is_negative(self) -> bool {
                false
            }
        }

        impl IsZero for $ty {
            #[inline]
            fn is_zero(self) -> bool {
                self == 0
            }
        }

        impl IsOne for $ty {
            #[inline]
            fn is_one(self) -> bool {
                self == 1
            }
        }

        impl Sgn for $ty {
            type Output = $ty;

            #[inline]
            fn sgn(self) -> Self::Output {
                (self > 0) as $ty
            }
        }

        impl Abs for $ty {
            type Output = $ty;

            #[inline]
            fn abs(self) -> Self::Output {
                self
            }
        }

        impl CheckedAbs for $ty {
            type Output = $ty;

            #[inline]
            fn checked_abs(self) -> Option<Self::Output> {
                Some(self)
            }
        }

        sign_traits_nonnegative_tests!($ty, $tests_mod);
    };
}

macro_rules! sign_traits_nonnegative_tests {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::elem::*;
            use crate::fns::*;
            use crate::types::Object;

            #[test]
            fn test_is_positive() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert!(!IsPositive::is_positive(zero));
                assert!(IsPositive::is_positive(one));
                assert!(IsPositive::is_positive(two));
                assert!(IsPositive::is_positive(four));

                assert_eq!(Object::new(two).is_positive(), IsPositive::is_positive(two));
            }

            #[test]
            fn test_is_negative() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert!(!IsNegative::is_negative(zero));
                assert!(!IsNegative::is_negative(one));
                assert!(!IsNegative::is_negative(two));
                assert!(!IsNegative::is_negative(four));

                assert_eq!(Object::new(two).is_negative(), IsNegative::is_negative(two));
            }

            #[test]
            fn test_is_zero() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;

                assert!(IsZero::is_zero(zero));
                assert!(!IsZero::is_zero(one));
                assert!(!IsZero::is_zero(two));

                assert_eq!(Object::new(zero).is_zero(), IsZero::is_zero(zero));
            }

            #[test]
            fn test_is_one() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;

                assert!(!IsOne::is_one(zero));
                assert!(IsOne::is_one(one));
                assert!(!IsOne::is_one(two));

                assert_eq!(Object::new(one).is_one(), IsOne::is_one(one));
            }

            #[test]
            fn test_sgn() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert_eq!(Sgn::sgn(zero), zero);
                assert_eq!(Sgn::sgn(one), one);
                assert_eq!(Sgn::sgn(two), one);
                assert_eq!(Sgn::sgn(four), one);

                assert_eq!(Object::new(two).sgn(), Object::new(Sgn::sgn(two)));
            }

            #[test]
            fn test_abs() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert_eq!(Abs::abs(zero), zero);
                assert_eq!(Abs::abs(one), one);
                assert_eq!(Abs::abs(two), two);
                assert_eq!(Abs::abs(four), four);

                assert_eq!(Object::new(two).abs(), Object::new(Abs::abs(two)));
            }

            #[test]
            fn test_checked_abs() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert_eq!(CheckedAbs::checked_abs(zero), Some(zero));
                assert_eq!(CheckedAbs::checked_abs(one), Some(one));
                assert_eq!(CheckedAbs::checked_abs(two), Some(two));
                assert_eq!(CheckedAbs::checked_abs(four), Some(four));

                assert_eq!(
                    Object::new(two).checked_abs(),
                    CheckedAbs::checked_abs(two).map(Object::new)
                );
            }
        }
    };
}

for_unsigned_ints!(impl_sign_traits_for_unsigned_int);

macro_rules! impl_sign_traits_for_unsigned_int_via_inner {
    ($ty:ty, $tests_mod:ident) => {
        impl IsPositive for $ty {
            #[inline]
            fn is_positive(self) -> bool {
                IsPositive::is_positive(self.0)
            }
        }

        impl IsNegative for $ty {
            #[inline]
            fn is_negative(self) -> bool {
                IsNegative::is_negative(self.0)
            }
        }

        impl IsZero for $ty {
            #[inline]
            fn is_zero(self) -> bool {
                IsZero::is_zero(self.0)
            }
        }

        impl IsOne for $ty {
            #[inline]
            fn is_one(self) -> bool {
                IsOne::is_one(self.0)
            }
        }

        impl Sgn for $ty {
            type Output = $ty;

            #[inline]
            fn sgn(self) -> Self::Output {
                Self(Sgn::sgn(self.0))
            }
        }

        impl Abs for $ty {
            type Output = $ty;

            #[inline]
            fn abs(self) -> Self::Output {
                Self(Abs::abs(self.0))
            }
        }

        impl CheckedAbs for $ty {
            type Output = $ty;

            #[inline]
            fn checked_abs(self) -> Option<Self::Output> {
                CheckedAbs::checked_abs(self.0).map(|x| Self(x))
            }
        }

        sign_traits_nonnegative_tests!($ty, $tests_mod);
    };
}

for_wrapping_unsigned_ints!(impl_sign_traits_for_unsigned_int_via_inner);
for_saturating_unsigned_ints!(impl_sign_traits_for_unsigned_int_via_inner);

macro_rules! impl_sign_traits_for_signed_int {
    ($ty:ty, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
        impl IsPositive for $ty {
            #[inline]
            fn is_positive(self) -> bool {
                <$ty>::is_positive(self)
            }
        }

        impl IsNegative for $ty {
            #[inline]
            fn is_negative(self) -> bool {
                <$ty>::is_negative(self)
            }
        }

        impl IsZero for $ty {
            #[inline]
            fn is_zero(self) -> bool {
                self == 0
            }
        }

        impl IsOne for $ty {
            #[inline]
            fn is_one(self) -> bool {
                self == 1
            }
        }

        impl Sgn for $ty {
            type Output = $ty;

            #[inline]
            fn sgn(self) -> Self::Output {
                <$ty>::signum(self)
            }
        }

        impl Abs for $ty {
            type Output = $ty;

            #[inline]
            fn abs(self) -> Self::Output {
                <$ty>::abs(self)
            }
        }

        impl CheckedAbs for $ty {
            type Output = $ty;

            #[inline]
            fn checked_abs(self) -> Option<Self::Output> {
                <$ty>::checked_abs(self)
            }
        }

        sign_traits_nonnegative_tests!($ty, $nonnegative_tests_mod);
        sign_traits_negative_tests!($ty, $negative_tests_mod);
    };
}

macro_rules! sign_traits_negative_tests {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::elem::*;
            use crate::fns::*;
            use crate::types::Object;

            #[test]
            fn test_is_positive() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert!(!IsPositive::is_positive(-zero));
                assert!(!IsPositive::is_positive(-one));
                assert!(!IsPositive::is_positive(-two));
                assert!(!IsPositive::is_positive(-four));

                assert_eq!(
                    Object::new(-two).is_positive(),
                    IsPositive::is_positive(-two)
                );
            }

            #[test]
            fn test_is_negative() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert!(!IsNegative::is_negative(-zero));
                assert!(IsNegative::is_negative(-one));
                assert!(IsNegative::is_negative(-two));
                assert!(IsNegative::is_negative(-four));

                assert_eq!(
                    Object::new(-two).is_negative(),
                    IsNegative::is_negative(-two)
                );
            }

            #[test]
            fn test_is_zero() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;

                assert!(IsZero::is_zero(-zero));
                assert!(!IsZero::is_zero(-one));
                assert!(!IsZero::is_zero(-two));

                assert_eq!(Object::new(-zero).is_zero(), IsZero::is_zero(-zero));
            }

            #[test]
            fn test_is_one() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;

                assert!(!IsOne::is_one(-zero));
                assert!(!IsOne::is_one(-one));
                assert!(!IsOne::is_one(-two));
                assert!(IsOne::is_one(one));

                assert_eq!(Object::new(one).is_one(), IsOne::is_one(one));
            }

            #[test]
            fn test_sgn() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                // Check if zero's sign is preserved for floats.
                assert_eq!(Sgn::sgn(-zero), -zero);

                assert_eq!(Sgn::sgn(-one), -one);
                assert_eq!(Sgn::sgn(-two), -one);
                assert_eq!(Sgn::sgn(-four), -one);

                assert_eq!(Object::new(-two).sgn(), Object::new(Sgn::sgn(-two)));
            }

            #[test]
            fn test_abs() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert_eq!(Abs::abs(-one), one);
                assert_eq!(Abs::abs(-two), two);
                assert_eq!(Abs::abs(-four), four);

                assert_eq!(Object::new(-two).abs(), Object::new(Abs::abs(-two)));
            }

            #[test]
            fn test_checked_abs() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert_eq!(CheckedAbs::checked_abs(-one), Some(one));
                assert_eq!(CheckedAbs::checked_abs(-two), Some(two));
                assert_eq!(CheckedAbs::checked_abs(-four), Some(four));

                assert_eq!(
                    Object::new(-two).checked_abs(),
                    CheckedAbs::checked_abs(-two).map(Object::new)
                );

                // TODO?: make it overflow?
            }
        }
    };
}

for_signed_ints!(impl_sign_traits_for_signed_int);

macro_rules! impl_sign_traits_for_signed_int_via_inner {
    ($ty:ty, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
        impl IsPositive for $ty {
            #[inline]
            fn is_positive(self) -> bool {
                IsPositive::is_positive(self.0)
            }
        }

        impl IsNegative for $ty {
            #[inline]
            fn is_negative(self) -> bool {
                IsNegative::is_negative(self.0)
            }
        }

        impl IsZero for $ty {
            #[inline]
            fn is_zero(self) -> bool {
                IsZero::is_zero(self.0)
            }
        }

        impl IsOne for $ty {
            #[inline]
            fn is_one(self) -> bool {
                IsOne::is_one(self.0)
            }
        }

        impl Sgn for $ty {
            type Output = $ty;

            #[inline]
            fn sgn(self) -> Self::Output {
                Self(Sgn::sgn(self.0))
            }
        }

        impl Abs for $ty {
            type Output = $ty;

            #[inline]
            fn abs(self) -> Self::Output {
                Self(Abs::abs(self.0))
            }
        }

        impl CheckedAbs for $ty {
            type Output = $ty;

            #[inline]
            fn checked_abs(self) -> Option<Self::Output> {
                CheckedAbs::checked_abs(self.0).map(|x| Self(x))
            }
        }

        sign_traits_nonnegative_tests!($ty, $nonnegative_tests_mod);
        sign_traits_negative_tests!($ty, $negative_tests_mod);
    };
}

for_wrapping_signed_ints!(impl_sign_traits_for_signed_int_via_inner);
for_saturating_signed_ints!(impl_sign_traits_for_signed_int_via_inner);

macro_rules! impl_sign_traits_for_float {
    ($ty:ty, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
        impl IsPositive for $ty {
            #[inline]
            fn is_positive(self) -> bool {
                self > 0.0
            }
        }

        impl IsNegative for $ty {
            #[inline]
            fn is_negative(self) -> bool {
                self < 0.0
            }
        }

        impl IsZero for $ty {
            #[inline]
            fn is_zero(self) -> bool {
                self == 0.0
            }
        }

        impl IsOne for $ty {
            #[inline]
            fn is_one(self) -> bool {
                self == 1.0
            }
        }

        impl Sgn for $ty {
            type Output = $ty;

            #[inline]
            fn sgn(self) -> Self::Output {
                // Rust's built-in `signum()` on floats returns 1 for +0 and
                // -1 for -0, which is unalgebraic, so we force +-0 to return
                // +-0 here (zero's sign is preserved).
                if self == 0.0 {
                    // Preserve the zero sign.
                    self
                } else {
                    <$ty>::signum(self)
                }
            }
        }

        impl Abs for $ty {
            type Output = $ty;

            #[inline]
            fn abs(self) -> Self::Output {
                <$ty>::abs(self)
            }
        }

        impl CheckedAbs for $ty {
            type Output = $ty;

            #[inline]
            fn checked_abs(self) -> Option<Self::Output> {
                Some(<$ty>::abs(self))
            }
        }

        sign_traits_nonnegative_tests!($ty, $nonnegative_tests_mod);
        sign_traits_negative_tests!($ty, $negative_tests_mod);
    };
}

impl_sign_traits_for_float!(f32, f32_nonnegative_tests, f32_negative_tests);
impl_sign_traits_for_float!(f64, f64_nonnegative_tests, f64_negative_tests);

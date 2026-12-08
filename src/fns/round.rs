// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::types::{NanmaxOrdered, NanminOrdered, Object};

/// Kit of rounding functions.
pub trait RoundFns: Round + Trunc + RoundTiesEven + Floor + Ceil {}
impl<T: Round + Trunc + RoundTiesEven + Floor + Ceil> RoundFns for T {}

/// Returns the nearest integer to `self`. If a value is half-way between two
/// integers, round away from `0.0`.
///
/// This function always returns the precise result.
pub trait Round {
    /// The resulting type after evaluating the function.
    type Output;

    /// Returns the nearest integer to `self`. If a value is half-way between two
    /// integers, round away from `0.0`.
    fn round(self) -> Self::Output;
}

impl_simple_trait_as_trait!(Round, (Round<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn round(self) -> Self::Output {
        Self(<B as Round>::round(self.0))
    }

});

impl_simple_trait_as_inherent!((Round<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns the nearest integer to `self`. If a value is half-way between two
    /// integers, round away from `0.0`.
    #[inline(always)]
    pub fn round(self) -> Self {
        Self(<B as Round>::round(self.0))
    }

});

/// Returns the integer part of `self`.
/// This means that non-integer numbers are always truncated towards zero.
///
/// This function always returns the precise result.
pub trait Trunc {
    /// The resulting type after evaluating the function.
    type Output;

    /// Returns the integer part of `self`.
    /// This means that non-integer numbers are always truncated towards zero.
    fn trunc(self) -> Self::Output;
}

impl_simple_trait_as_trait!(Trunc, (Trunc<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn trunc(self) -> Self::Output {
        Self(<B as Trunc>::trunc(self.0))
    }

});

impl_simple_trait_as_inherent!((Trunc<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns the integer part of `self`.
    /// This means that non-integer numbers are always truncated towards zero.
    #[inline(always)]
    pub fn trunc(self) -> Self {
        Self(<B as Trunc>::trunc(self.0))
    }

});

/// Returns the nearest integer to a number. Rounds half-way cases to the number
/// with an even least significant digit.
///
/// This function always returns the precise result.
pub trait RoundTiesEven {
    /// The resulting type after evaluating the function.
    type Output;

    /// Returns the nearest integer to a number. Rounds half-way cases to the number
    /// with an even least significant digit.
    fn round_ties_even(self) -> Self::Output;
}

impl_simple_trait_as_trait!(RoundTiesEven, (RoundTiesEven<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn round_ties_even(self) -> Self::Output {
        Self(<B as RoundTiesEven>::round_ties_even(self.0))
    }

});

impl_simple_trait_as_inherent!((RoundTiesEven<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns the nearest integer to a number. Rounds half-way cases to the number
    /// with an even least significant digit.
    #[inline(always)]
    pub fn round_ties_even(self) -> Self {
        Self(<B as RoundTiesEven>::round_ties_even(self.0))
    }

});

/// Returns the largest integer that is less than or equal to `self`.
///
/// This function always returns the precise result.
pub trait Floor {
    /// The resulting type after evaluating the function.
    type Output;

    /// Returns the largest integer that is less than or equal to `self`.
    fn floor(self) -> Self::Output;
}

impl_simple_trait_as_trait!(Floor, (Floor<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn floor(self) -> Self::Output {
        Self(<B as Floor>::floor(self.0))
    }

});

impl_simple_trait_as_inherent!((Floor<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns the largest integer that is less than or equal to `self`.
    #[inline(always)]
    pub fn floor(self) -> Self {
        Self(<B as Floor>::floor(self.0))
    }

});

/// Returns the smallest integer that is greater than or equal to `self`.
///
/// This function always returns the precise result.
pub trait Ceil {
    /// The resulting type after evaluating the function.
    type Output;

    /// Returns the smallest integer that is greater than or equal to `self`.
    fn ceil(self) -> Self::Output;
}

impl_simple_trait_as_trait!(Ceil, (Ceil<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn ceil(self) -> Self::Output {
        Self(<B as Ceil>::ceil(self.0))
    }

});

impl_simple_trait_as_inherent!((Ceil<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns the smallest integer that is greater than or equal to `self`.
    #[inline(always)]
    pub fn ceil(self) -> Self {
        Self(<B as Ceil>::ceil(self.0))
    }

});

macro_rules! impl_round_traits_for_int {
    (
        $ty:ty
    ) => {
        impl Round for $ty {
            type Output = $ty;

            #[inline]
            fn round(self) -> Self::Output {
                self
            }
        }

        impl Trunc for $ty {
            type Output = $ty;

            #[inline]
            fn trunc(self) -> Self::Output {
                self
            }
        }

        impl RoundTiesEven for $ty {
            type Output = $ty;

            #[inline]
            fn round_ties_even(self) -> Self::Output {
                self
            }
        }

        impl Floor for $ty {
            type Output = $ty;

            #[inline]
            fn floor(self) -> Self::Output {
                self
            }
        }

        impl Ceil for $ty {
            type Output = $ty;

            #[inline]
            fn ceil(self) -> Self::Output {
                self
            }
        }
    };
    ($ty:ty, $nonnegative_tests_mod:ident) => {
        impl_round_traits_for_int!($ty);

        // TODO: Let's implement tests too.
        // We can't reuse existing tests because these contain fractional numbers.
        //test_round_traits_nonnegative!($ty, $nonnegative_tests_mod);
    };
    ($ty:ty, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
        impl_round_traits_for_int!($ty, $nonnegative_tests_mod);

        // TODO: Let's implement tests too.
        // We can't reuse existing tests because these contain fractional numbers.
        //test_round_traits_negative!($ty, $negative_tests_mod);
    };
}

#[cfg(any(feature = "std", feature = "libm"))]
macro_rules! impl_round_traits_for_float {
    (
        $ty:ty,
        $round:path,
        $trunc:path,
        $round_ties_even:path,
        $floor:path,
        $ceil:path,
        $nonnegative_tests_mod:ident,
        $negative_tests_mod:ident
    ) => {
        impl Round for $ty {
            type Output = $ty;

            #[inline]
            fn round(self) -> Self::Output {
                $round(self)
            }
        }

        impl Trunc for $ty {
            type Output = $ty;

            #[inline]
            fn trunc(self) -> Self::Output {
                $trunc(self)
            }
        }

        impl RoundTiesEven for $ty {
            type Output = $ty;

            #[inline]
            fn round_ties_even(self) -> Self::Output {
                $round_ties_even(self)
            }
        }

        impl Floor for $ty {
            type Output = $ty;

            #[inline]
            fn floor(self) -> Self::Output {
                $floor(self)
            }
        }

        impl Ceil for $ty {
            type Output = $ty;

            #[inline]
            fn ceil(self) -> Self::Output {
                $ceil(self)
            }
        }

        test_round_traits_nonnegative!($ty, $nonnegative_tests_mod);
        test_round_traits_negative!($ty, $negative_tests_mod);
    };
}

#[cfg(any(feature = "std", feature = "libm"))]
macro_rules! test_round_traits_nonnegative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::elem::*;
            use crate::fns::*;
            use crate::types::Object;

            #[test]
            fn test_round() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;
                let half = one / two;
                let one_and_half = one + half;
                let two_and_half = two + half;

                assert_eq!(Round::round(zero), zero);
                assert_eq!(Round::round(one), one);
                assert_eq!(Round::round(two), two);
                assert_eq!(Round::round(four), four);
                assert_eq!(Round::round(half), one);
                assert_eq!(Round::round(one_and_half), two);
                assert_eq!(Round::round(two_and_half), two + one);

                assert_eq!(
                    Object::new(one_and_half).round(),
                    Object::new(Round::round(one_and_half))
                );
            }

            #[test]
            fn test_trunc() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;
                let half = one / two;
                let one_and_half = one + half;
                let two_and_half = two + half;

                assert_eq!(Trunc::trunc(zero), zero);
                assert_eq!(Trunc::trunc(one), one);
                assert_eq!(Trunc::trunc(two), two);
                assert_eq!(Trunc::trunc(four), four);
                assert_eq!(Trunc::trunc(half), zero);
                assert_eq!(Trunc::trunc(one_and_half), one);
                assert_eq!(Trunc::trunc(two_and_half), two);

                assert_eq!(
                    Object::new(one_and_half).trunc(),
                    Object::new(Trunc::trunc(one_and_half))
                );
            }

            #[test]
            fn test_round_ties_even() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;
                let half = one / two;
                let one_and_half = one + half;
                let two_and_half = two + half;

                assert_eq!(RoundTiesEven::round_ties_even(zero), zero);
                assert_eq!(RoundTiesEven::round_ties_even(one), one);
                assert_eq!(RoundTiesEven::round_ties_even(two), two);
                assert_eq!(RoundTiesEven::round_ties_even(four), four);
                assert_eq!(RoundTiesEven::round_ties_even(half), zero);
                assert_eq!(RoundTiesEven::round_ties_even(one_and_half), two);
                assert_eq!(RoundTiesEven::round_ties_even(two_and_half), two);

                assert_eq!(
                    Object::new(one_and_half).round_ties_even(),
                    Object::new(RoundTiesEven::round_ties_even(one_and_half))
                );
            }

            #[test]
            fn test_floor() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;
                let half = one / two;
                let one_and_half = one + half;
                let two_and_half = two + half;

                assert_eq!(Floor::floor(zero), zero);
                assert_eq!(Floor::floor(one), one);
                assert_eq!(Floor::floor(two), two);
                assert_eq!(Floor::floor(four), four);
                assert_eq!(Floor::floor(half), zero);
                assert_eq!(Floor::floor(one_and_half), one);
                assert_eq!(Floor::floor(two_and_half), two);

                assert_eq!(
                    Object::new(one_and_half).floor(),
                    Object::new(Floor::floor(one_and_half))
                );
            }

            #[test]
            fn test_ceil() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;
                let half = one / two;
                let one_and_half = one + half;
                let two_and_half = two + half;

                assert_eq!(Ceil::ceil(zero), zero);
                assert_eq!(Ceil::ceil(one), one);
                assert_eq!(Ceil::ceil(two), two);
                assert_eq!(Ceil::ceil(four), four);
                assert_eq!(Ceil::ceil(half), one);
                assert_eq!(Ceil::ceil(one_and_half), two);
                assert_eq!(Ceil::ceil(two_and_half), two + one);

                assert_eq!(
                    Object::new(one_and_half).ceil(),
                    Object::new(Ceil::ceil(one_and_half))
                );
            }
        }
    };
}

#[cfg(any(feature = "std", feature = "libm"))]
macro_rules! test_round_traits_negative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::elem::*;
            use crate::fns::*;
            use crate::types::Object;

            #[test]
            fn test_round() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let half = one / two;
                let one_and_half = one + half;
                let two_and_half = two + half;

                assert_eq!(Round::round(-one), -one);
                assert_eq!(Round::round(-two), -two);
                assert_eq!(Round::round(-half), -one);
                assert_eq!(Round::round(-one_and_half), -two);
                assert_eq!(Round::round(-two_and_half), -(two + one));

                assert_eq!(
                    Object::new(-one_and_half).round(),
                    Object::new(Round::round(-one_and_half))
                );
            }

            #[test]
            fn test_trunc() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let half = one / two;
                let one_and_half = one + half;
                let two_and_half = two + half;

                assert_eq!(Trunc::trunc(-one), -one);
                assert_eq!(Trunc::trunc(-two), -two);
                assert_eq!(Trunc::trunc(-half), <$ty as AssocConstZero>::ZERO);
                assert_eq!(Trunc::trunc(-one_and_half), -one);
                assert_eq!(Trunc::trunc(-two_and_half), -two);

                assert_eq!(
                    Object::new(-one_and_half).trunc(),
                    Object::new(Trunc::trunc(-one_and_half))
                );
            }

            #[test]
            fn test_round_ties_even() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let half = one / two;
                let one_and_half = one + half;
                let two_and_half = two + half;

                assert_eq!(RoundTiesEven::round_ties_even(-one), -one);
                assert_eq!(RoundTiesEven::round_ties_even(-two), -two);
                assert_eq!(
                    RoundTiesEven::round_ties_even(-half),
                    <$ty as AssocConstZero>::ZERO
                );
                assert_eq!(RoundTiesEven::round_ties_even(-one_and_half), -two);
                assert_eq!(RoundTiesEven::round_ties_even(-two_and_half), -two);

                assert_eq!(
                    Object::new(-one_and_half).round_ties_even(),
                    Object::new(RoundTiesEven::round_ties_even(-one_and_half))
                );
            }

            #[test]
            fn test_floor() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let half = one / two;
                let one_and_half = one + half;
                let two_and_half = two + half;

                assert_eq!(Floor::floor(-one), -one);
                assert_eq!(Floor::floor(-two), -two);
                assert_eq!(Floor::floor(-half), -one);
                assert_eq!(Floor::floor(-one_and_half), -two);
                assert_eq!(Floor::floor(-two_and_half), -(two + one));

                assert_eq!(
                    Object::new(-one_and_half).floor(),
                    Object::new(Floor::floor(-one_and_half))
                );
            }

            #[test]
            fn test_ceil() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let half = one / two;
                let one_and_half = one + half;
                let two_and_half = two + half;

                assert_eq!(Ceil::ceil(-one), -one);
                assert_eq!(Ceil::ceil(-two), -two);
                assert_eq!(Ceil::ceil(-half), <$ty as AssocConstZero>::ZERO);
                assert_eq!(Ceil::ceil(-one_and_half), -one);
                assert_eq!(Ceil::ceil(-two_and_half), -two);

                assert_eq!(
                    Object::new(-one_and_half).ceil(),
                    Object::new(Ceil::ceil(-one_and_half))
                );
            }
        }
    };
}

for_all_signed_ints!(impl_round_traits_for_int);

for_all_unsigned_ints!(impl_round_traits_for_int);

#[cfg(feature = "std")]
impl_round_traits_for_float!(
    f32,
    f32::round,
    f32::trunc,
    f32::round_ties_even,
    f32::floor,
    f32::ceil,
    f32_nonnegative_tests,
    f32_negative_tests
);
#[cfg(feature = "std")]
impl_round_traits_for_float!(
    f64,
    f64::round,
    f64::trunc,
    f64::round_ties_even,
    f64::floor,
    f64::ceil,
    f64_nonnegative_tests,
    f64_negative_tests
);
#[cfg(all(not(feature = "std"), feature = "libm"))]
impl_round_traits_for_float!(
    f32,
    libm::roundf,
    libm::truncf,
    libm::roundevenf,
    libm::floorf,
    libm::ceilf,
    f32_nonnegative_tests,
    f32_negative_tests
);
#[cfg(all(not(feature = "std"), feature = "libm"))]
impl_round_traits_for_float!(
    f64,
    libm::round,
    libm::trunc,
    libm::roundeven,
    libm::floor,
    libm::ceil,
    f64_nonnegative_tests,
    f64_negative_tests
);

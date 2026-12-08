// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::fns::Abs;
use crate::types::{NanmaxOrdered, NanminOrdered, Object};

/// Calculate the greatest common divisor (GCD) and least common multiple (LCM)
/// together.
///
/// Could be more efficient than calling [`Gcd::gcd`] and [`Lcm::lcm`]
/// individually with identical inputs.
pub trait GcdLcm<Rhs = Self> {
    /// The resulting type after evaluating the function.
    type Output;

    /// Calculate the greatest common divisor (GCD) and least common multiple
    /// (LCM) together.
    fn gcd_lcm(self, rhs: Rhs) -> (Self::Output, Self::Output);
}

impl_rhs_trait_as_trait!(GcdLcm, eq_output; [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn gcd_lcm(self, rhs: Rhs) -> (Self::Output, Self::Output) {
        let (gcd, lcm) = <B as GcdLcm<Rhs>>::gcd_lcm(self.0, rhs);

        (Self(gcd), Self(lcm))
    }

});

impl_rhs_trait_as_inherent!(GcdLcm; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Calculate the greatest common divisor (GCD) and least common multiple
    /// (LCM) together.
    #[inline(always)]
    pub fn gcd_lcm<Rhs>(
        self,
        rhs: Rhs,
    ) -> (
        Self,
        Self,
    )
    where
        B: GcdLcm<Rhs, Output = B>,
    {
        let (gcd, lcm) = <B as GcdLcm<Rhs>>::gcd_lcm(self.0, rhs);

        (Self(gcd), Self(lcm))
    }

});

/// Calculate the greatest common divisor (GCD).
pub trait Gcd<Rhs = Self> {
    /// The resulting type after evaluating the function.
    type Output;

    /// Calculate the greatest common divisor (GCD).
    fn gcd(self, rhs: Rhs) -> Self::Output;
}

impl_rhs_trait_as_trait!(Gcd, eq_output; [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn gcd(self, rhs: Rhs) -> Self::Output {
        Self(<B as Gcd<Rhs>>::gcd(self.0, rhs))
    }

});

impl_rhs_trait_as_inherent!(Gcd; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Calculate the greatest common divisor (GCD).
    #[inline(always)]
    pub fn gcd<Rhs>(self, rhs: Rhs) -> Self
    where
        B: Gcd<Rhs, Output = B>,
    {
        Self(<B as Gcd<Rhs>>::gcd(self.0, rhs))
    }

});

/// Calculate the least common multiple (LCM).
pub trait Lcm<Rhs = Self> {
    /// The resulting type after evaluating the function.
    type Output;

    /// Calculate the least common multiple (LCM).
    fn lcm(self, rhs: Rhs) -> Self::Output;
}

impl_rhs_trait_as_trait!(Lcm, eq_output; [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn lcm(self, rhs: Rhs) -> Self::Output {
        Self(<B as Lcm<Rhs>>::lcm(self.0, rhs))
    }

});

impl_rhs_trait_as_inherent!(Lcm; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Calculate the least common multiple (LCM).
    #[inline(always)]
    pub fn lcm<Rhs>(self, rhs: Rhs) -> Self
    where
        B: Lcm<Rhs, Output = B>,
    {
        Self(<B as Lcm<Rhs>>::lcm(self.0, rhs))
    }

});

macro_rules! impl_gcd_lcm_for_int {
    ($t:ty) => {
        impl GcdLcm for $t {
            type Output = $t;

            #[inline]
            fn gcd_lcm(self, rhs: $t) -> ($t, $t) {
                let gcd = Gcd::gcd(self, rhs);

                if self == 0 && rhs == 0 {
                    return (gcd, 0);
                }

                (gcd, Abs::abs(self * (rhs / gcd)))
            }
        }

        impl Gcd for $t {
            type Output = $t;

            #[inline]
            fn gcd(mut self, mut rhs: $t) -> $t {
                // Stein's algorithm.

                // `gcd(x,0)` and `gcd(0,x)` are usually defined to evaluate to
                // `|x|`, we do so too.
                if self == 0 || rhs == 0 {
                    return Abs::abs(self | rhs);
                }

                // First find common factors of 2, since these are cheap to
                // handle in base-2.
                let shift = (self | rhs).trailing_zeros();

                // Stein's algorithm operates on positive numbers, so we take
                // absolute value.
                self = Abs::abs(self);
                rhs = Abs::abs(rhs);

                // Bitwise shift, a cheap operation, corresponds to division
                // by 2. So we use it to avoid wasting compute on a loop for
                // factors of 2.
                self >>= self.trailing_zeros();
                rhs >>= rhs.trailing_zeros();

                while self != rhs {
                    if self > rhs {
                        self -= rhs;
                        self >>= self.trailing_zeros();
                    } else {
                        rhs -= self;
                        rhs >>= rhs.trailing_zeros();
                    }
                }

                // Multiply the skipped factors of 2 back into the result.
                self << shift
            }
        }

        impl Lcm for $t {
            type Output = $t;

            #[inline]
            fn lcm(self, rhs: $t) -> $t {
                if self == 0 && rhs == 0 {
                    return 0;
                }

                // `lcm(a, b) = |a * (b / gcd(a, b))|`. We divide before
                // multiplying to make overflow less likely.
                Abs::abs(self * (rhs / Gcd::gcd(self, rhs)))
            }
        }
    };
    ($t:ty, $nonnegative_tests_mod:ident) => {
        impl_gcd_lcm_for_int!($t);

        test_gcd_lcm_traits_int_nonnegative!($t, $nonnegative_tests_mod);
    };
    ($t:ty, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
        impl_gcd_lcm_for_int!($t);

        test_gcd_lcm_traits_int_nonnegative!($t, $nonnegative_tests_mod);
        test_gcd_lcm_traits_int_negative!($t, $negative_tests_mod);
    };
}

macro_rules! test_gcd_lcm_traits_int_nonnegative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::elem::*;
            use crate::fns::*;
            use crate::types::Object;

            #[test]
            fn test_gcd() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let four = two + two;
                let six = three + three;
                let seven = six + one;
                let eight = four + four;
                let twelve = six + six;

                assert_eq!(Gcd::gcd(zero, zero), zero);
                assert_eq!(Gcd::gcd(three, seven), one);
                assert_eq!(Gcd::gcd(seven, three), one);
                assert_eq!(Gcd::gcd(two, four), two);
                assert_eq!(Gcd::gcd(four, two), two);
                assert_eq!(Gcd::gcd(four, six), two);
                assert_eq!(Gcd::gcd(six, four), two);
                assert_eq!(Gcd::gcd(eight, twelve), four);
                assert_eq!(Gcd::gcd(twelve, eight), four);
                assert_eq!(Gcd::gcd(zero, eight), eight);
                assert_eq!(Gcd::gcd(eight, zero), eight);
                assert_eq!(Gcd::gcd(twelve, twelve), twelve);

                assert_eq!(
                    Object::new(twelve).gcd(eight),
                    Object::new(Gcd::gcd(twelve, eight))
                );
            }

            #[test]
            fn test_lcm() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let four = two + two;
                let six = three + three;
                let seven = six + one;
                let eight = four + four;
                let twelve = six + six;
                let twenty_one = seven * three;
                let twenty_four = twelve + twelve;

                assert_eq!(Lcm::lcm(zero, zero), zero);
                assert_eq!(Lcm::lcm(three, seven), twenty_one);
                assert_eq!(Lcm::lcm(seven, three), twenty_one);
                assert_eq!(Lcm::lcm(two, four), four);
                assert_eq!(Lcm::lcm(four, two), four);
                assert_eq!(Lcm::lcm(four, six), twelve);
                assert_eq!(Lcm::lcm(six, four), twelve);
                assert_eq!(Lcm::lcm(eight, twelve), twenty_four);
                assert_eq!(Lcm::lcm(twelve, eight), twenty_four);
                assert_eq!(Lcm::lcm(zero, eight), zero);
                assert_eq!(Lcm::lcm(eight, zero), zero);
                assert_eq!(Lcm::lcm(twelve, twelve), twelve);

                assert_eq!(
                    Object::new(twelve).lcm(eight),
                    Object::new(Lcm::lcm(twelve, eight))
                );
            }

            #[test]
            fn test_gcd_lcm() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let four = two + two;
                let six = three + three;
                let seven = six + one;
                let eight = four + four;
                let twelve = six + six;
                let twenty_one = seven * three;
                let twenty_four = twelve + twelve;

                assert_eq!(GcdLcm::gcd_lcm(zero, zero), (zero, zero));
                assert_eq!(GcdLcm::gcd_lcm(three, seven), (one, twenty_one));
                assert_eq!(GcdLcm::gcd_lcm(seven, three), (one, twenty_one));
                assert_eq!(GcdLcm::gcd_lcm(two, four), (two, four));
                assert_eq!(GcdLcm::gcd_lcm(four, two), (two, four));
                assert_eq!(GcdLcm::gcd_lcm(four, six), (two, twelve));
                assert_eq!(GcdLcm::gcd_lcm(six, four), (two, twelve));
                assert_eq!(GcdLcm::gcd_lcm(eight, twelve), (four, twenty_four));
                assert_eq!(GcdLcm::gcd_lcm(twelve, eight), (four, twenty_four));
                assert_eq!(GcdLcm::gcd_lcm(zero, eight), (eight, zero));
                assert_eq!(GcdLcm::gcd_lcm(eight, zero), (eight, zero));
                assert_eq!(GcdLcm::gcd_lcm(twelve, twelve), (twelve, twelve));

                let (gcd, lcm) = GcdLcm::gcd_lcm(twelve, eight);

                assert_eq!(
                    Object::new(twelve).gcd_lcm(eight),
                    (Object::new(gcd), Object::new(lcm))
                );
            }
        }
    };
}

macro_rules! test_gcd_lcm_traits_int_negative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::elem::*;
            use crate::fns::*;
            use crate::types::Object;

            #[test]
            fn test_gcd() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let four = two + two;
                let six = three + three;
                let seven = six + one;
                let eight = four + four;
                let twelve = six + six;

                assert_eq!(Gcd::gcd(zero, -zero), zero);
                assert_eq!(Gcd::gcd(-three, seven), one);
                assert_eq!(Gcd::gcd(-seven, three), one);
                assert_eq!(Gcd::gcd(-two, -four), two);
                assert_eq!(Gcd::gcd(-four, -two), two);
                assert_eq!(Gcd::gcd(-four, six), two);
                assert_eq!(Gcd::gcd(-six, four), two);
                assert_eq!(Gcd::gcd(eight, -twelve), four);
                assert_eq!(Gcd::gcd(twelve, -eight), four);
                assert_eq!(Gcd::gcd(-zero, eight), eight);
                assert_eq!(Gcd::gcd(-eight, zero), eight);
                assert_eq!(Gcd::gcd(-twelve, -twelve), twelve);

                assert_eq!(
                    Object::new(twelve).gcd(-eight),
                    Object::new(Gcd::gcd(twelve, -eight))
                );
            }

            #[test]
            fn test_lcm() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let four = two + two;
                let six = three + three;
                let seven = six + one;
                let eight = four + four;
                let twelve = six + six;
                let twenty_one = seven * three;
                let twenty_four = twelve + twelve;

                assert_eq!(Lcm::lcm(zero, -zero), zero);
                assert_eq!(Lcm::lcm(-three, seven), twenty_one);
                assert_eq!(Lcm::lcm(-seven, three), twenty_one);
                assert_eq!(Lcm::lcm(two, -four), four);
                assert_eq!(Lcm::lcm(four, -two), four);
                assert_eq!(Lcm::lcm(-four, six), twelve);
                assert_eq!(Lcm::lcm(-six, four), twelve);
                assert_eq!(Lcm::lcm(eight, -twelve), twenty_four);
                assert_eq!(Lcm::lcm(twelve, -eight), twenty_four);
                assert_eq!(Lcm::lcm(-zero, eight), zero);
                assert_eq!(Lcm::lcm(-eight, zero), zero);
                assert_eq!(Lcm::lcm(twelve, twelve), twelve);

                assert_eq!(
                    Object::new(twelve).lcm(-eight),
                    Object::new(Lcm::lcm(twelve, -eight))
                );
            }

            #[test]
            fn test_gcd_lcm() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let four = two + two;
                let six = three + three;
                let seven = six + one;
                let eight = four + four;
                let twelve = six + six;
                let twenty_one = seven * three;
                let twenty_four = twelve + twelve;

                assert_eq!(GcdLcm::gcd_lcm(zero, -zero), (zero, zero));
                assert_eq!(GcdLcm::gcd_lcm(-three, seven), (one, twenty_one));
                assert_eq!(GcdLcm::gcd_lcm(-seven, three), (one, twenty_one));
                assert_eq!(GcdLcm::gcd_lcm(two, -four), (two, four));
                assert_eq!(GcdLcm::gcd_lcm(four, -two), (two, four));
                assert_eq!(GcdLcm::gcd_lcm(-four, six), (two, twelve));
                assert_eq!(GcdLcm::gcd_lcm(-six, four), (two, twelve));
                assert_eq!(GcdLcm::gcd_lcm(eight, -twelve), (four, twenty_four));
                assert_eq!(GcdLcm::gcd_lcm(twelve, -eight), (four, twenty_four));
                assert_eq!(GcdLcm::gcd_lcm(-zero, eight), (eight, zero));
                assert_eq!(GcdLcm::gcd_lcm(-eight, zero), (eight, zero));
                assert_eq!(GcdLcm::gcd_lcm(twelve, twelve), (twelve, twelve));

                let (gcd, lcm) = GcdLcm::gcd_lcm(twelve, -eight);

                assert_eq!(
                    Object::new(twelve).gcd_lcm(-eight),
                    (Object::new(gcd), Object::new(lcm))
                );
            }
        }
    };
}

for_unsigned_ints!(impl_gcd_lcm_for_int);

for_signed_ints!(impl_gcd_lcm_for_int);

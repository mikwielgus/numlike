// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::types::{NanmaxOrdered, NanminOrdered, Object};

/// Returns the squared magnitude (typically the L2 norm squared).
pub trait SqrMag {
    /// The resulting type after evaluating the function.
    type Output;

    /// Returns the squared magnitude (typically the L2 norm squared).
    fn sqr_mag(self) -> Self::Output;
}

impl_simple_trait_as_trait!(SqrMag, (SqrMag<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn sqr_mag(self) -> Self::Output {
        Self(<B as SqrMag>::sqr_mag(self.0))
    }
});

impl_simple_trait_as_inherent!((SqrMag<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Computes the absolute value of `self`.
    #[inline(always)]
    pub fn sqr_mag(self) -> Self {
        Self(<B as SqrMag>::sqr_mag(self.0))
    }
});

/// Returns the magnitude (typically the L2 norm).
pub trait Mag {
    /// The resulting type after evaluating the function.
    type Output;

    /// Returns the magnitude (typically the L2 norm).
    fn mag(self) -> Self::Output;
}

impl_simple_trait_as_trait!(Mag, (Mag<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn mag(self) -> Self::Output {
        Self(<B as Mag>::mag(self.0))
    }
});

impl_simple_trait_as_inherent!((Mag<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Computes the absolute value of `self`.
    #[inline(always)]
    pub fn mag(self) -> Self {
        Self(<B as Mag>::mag(self.0))
    }
});

macro_rules! impl_norm_traits {
    //($ty:ty, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
    ($ty:ty $(, $rest:ident)*) => {
        impl Mag for $ty {
            type Output = $ty;

            #[inline]
            fn mag(self) -> Self::Output {
                self
            }
        }

        impl SqrMag for $ty {
            type Output = $ty;

            #[inline]
            fn sqr_mag(self) -> Self::Output {
                self
            }
        }

        // TODO: tests. ($nonnegative_tests_mod, $negative_tests_mod)
    };
}

for_signed_ints!(impl_norm_traits);
for_unsigned_ints!(impl_norm_traits);
for_wrapping_signed_ints!(impl_norm_traits);
for_saturating_signed_ints!(impl_norm_traits);

// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A wrapper to turn this library's trait methods into inherent methods.

use core::ops::{
    Add, AddAssign, BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Div, DivAssign,
    Mul, MulAssign, Neg, Not, Rem, RemAssign, Shl, ShlAssign, Shr, ShrAssign, Sub, SubAssign,
};

use super::nanfix::{NanmaxOrdered, NanminOrdered};

/// A wrapper to turn this library's trait methods into inherent methods.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Object<B>(pub B);

impl<B> Object<B> {
    // TODO: Remove constructor and dissolve functions, these aren't typically
    // provided for all-pub types.

    /// Wrap the backend inside an object type.
    #[inline(always)]
    pub fn new(backend: B) -> Self {
        Self(backend)
    }

    /// Unwrap the backend out of the object wrapper type.
    #[inline(always)]
    pub fn dissolve(self) -> B {
        self.0
    }
}

impl_simple_trait_as_trait!(Add, (Add<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }

});

impl_simple_trait_as_trait!(AddAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }

});

impl_simple_trait_as_trait!(Sub, (Sub<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }

});

impl_simple_trait_as_trait!(SubAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }

});

impl_simple_trait_as_trait!(Mul, (Mul<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn mul(self, rhs: Self) -> Self::Output {
        Self(self.0 * rhs.0)
    }

});

impl_simple_trait_as_trait!(MulAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn mul_assign(&mut self, rhs: Self) {
        self.0 *= rhs.0;
    }

});

impl_simple_trait_as_trait!(Div, (Div<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn div(self, rhs: Self) -> Self::Output {
        Self(self.0 / rhs.0)
    }

});

impl_simple_trait_as_trait!(DivAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn div_assign(&mut self, rhs: Self) {
        self.0 /= rhs.0;
    }

});

impl_simple_trait_as_trait!(Rem, (Rem<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn rem(self, rhs: Self) -> Self::Output {
        Self(self.0 % rhs.0)
    }

});

impl_simple_trait_as_trait!(RemAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn rem_assign(&mut self, rhs: Self) {
        self.0 %= rhs.0;
    }

});

impl_simple_trait_as_trait!(Neg, (Neg<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn neg(self) -> Self::Output {
        Self(-self.0)
    }

});

impl_simple_trait_as_trait!(BitAnd, (BitAnd<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }

});

impl_simple_trait_as_trait!(BitAndAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }

});

impl_simple_trait_as_trait!(BitOr, (BitOr<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }

});

impl_simple_trait_as_trait!(BitOrAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }

});

impl_simple_trait_as_trait!(BitXor, (BitXor<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn bitxor(self, rhs: Self) -> Self::Output {
        Self(self.0 ^ rhs.0)
    }

});

impl_simple_trait_as_trait!(BitXorAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
    }

});

impl_simple_trait_as_trait!(Not, (Not<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn not(self) -> Self::Output {
        Self(!self.0)
    }

});

impl_simple_trait_as_trait!(Shl, (Shl<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn shl(self, rhs: Self) -> Self::Output {
        Self(self.0 << rhs.0)
    }

});

impl_simple_trait_as_trait!(ShlAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn shl_assign(&mut self, rhs: Self) {
        self.0 <<= rhs.0;
    }

});

impl_simple_trait_as_trait!(Shr, (Shr<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn shr(self, rhs: Self) -> Self::Output {
        Self(self.0 >> rhs.0)
    }

});

impl_simple_trait_as_trait!(ShrAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn shr_assign(&mut self, rhs: Self) {
        self.0 >>= rhs.0;
    }

});

#[cfg(feature = "maplike")]
impl_maplike_traits_for_scalar!(T, Object);

#[cfg(feature = "undoredo")]
impl_undoredo_traits_for_scalar!(T, Object);

// TODO: the remaining traits.

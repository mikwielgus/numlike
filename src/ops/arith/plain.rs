// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use core::ops::{
    Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign,
};

use crate::types::{NanmaxOrdered, NanminOrdered, Object};

/// Kit of arithmetic and fused arithmetic operations, including assign variants.
pub trait FullArithOps<Rhs = Self>:
    ArithOps<Rhs> + ArithAssignOps<Rhs> + FusedArithOps<Rhs> + FusedArithAssignOps<Rhs>
{
}
impl<Rhs, T: ArithOps<Rhs> + ArithAssignOps<Rhs> + FusedArithOps<Rhs> + FusedArithAssignOps<Rhs>>
    FullArithOps<Rhs> for T
{
}

/// Kit of fused arithmetic operations.
pub trait FusedArithOps<Rhs = Self>: MulAdd<Rhs, Rhs> {}
impl<Rhs, T: MulAdd<Rhs, Rhs>> FusedArithOps<Rhs> for T {}

/// Fused multiply-add. Computes `(self * a) + b` with only one rounding
/// error, yielding a more accurate result than an unfused multiply-add.
///
/// Using `mul_add` *may* be more performant than an unfused multiply-add if
/// the target architecture has a dedicated `fma` CPU instruction. However,
/// this is not always true, and will be heavily dependant on designing
/// algorithms with specific target hardware in mind.
pub trait MulAdd<A = Self, B = Self> {
    /// The resulting type after applying the operation.
    type Output;

    /// Fused multiply-add. Computes `(self * a) + b` with only one rounding
    /// error, yielding a more accurate result than an unfused multiply-add.
    fn mul_add(self, a: A, b: B) -> Self::Output;
}

impl_simple_trait_as_trait!(MulAdd, (MulAdd<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn mul_add(self, a: Self, b: Self) -> Self::Output {
        Self(<B as MulAdd>::mul_add(self.0, a.0, b.0))
    }

});

impl_simple_trait_as_inherent!((MulAdd<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Fused multiply-add. Computes `(self * a) + b` with only one rounding
    /// error, yielding a more accurate result than an unfused multiply-add.
    #[inline(always)]
    pub fn mul_add(self, a: Self, b: Self) -> Self {
        Self(<B as MulAdd>::mul_add(self.0, a.0, b.0))
    }

});

/// Kit of fused arithmetic assignment operations.
pub trait FusedArithAssignOps<Rhs = Self>: MulAddAssign<Rhs, Rhs> {}
impl<Rhs, T: MulAddAssign<Rhs, Rhs>> FusedArithAssignOps<Rhs> for T {}

/// Fused multiply-add assignment. Computes `*self = (*self * a) + b` with
/// only one rounding error, yielding a more accurate result than an unfused
/// multiply-add.
pub trait MulAddAssign<A = Self, B = Self> {
    /// Fused multiply-add assignment. Computes `*self = (*self * a) + b` with
    /// only one rounding error, yielding a more accurate result than an unfused
    /// multiply-add.
    fn mul_add_assign(&mut self, a: A, b: B);
}

impl_simple_trait_as_trait!(MulAddAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn mul_add_assign(&mut self, a: Self, b: Self) {
        <B as MulAddAssign>::mul_add_assign(&mut self.0, a.0, b.0)
    }

});

impl_simple_trait_as_inherent!(MulAddAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Fused multiply-add assignment. Computes `*self = (*self * a) + b` with
    /// only one rounding error, yielding a more accurate result than an unfused
    /// multiply-add.
    #[inline(always)]
    pub fn mul_add_assign(&mut self, a: Self, b: Self) {
        <B as MulAddAssign>::mul_add_assign(&mut self.0, a.0, b.0)
    }

});

/// Kit of arithmetic operations.
pub trait ArithOps<Rhs = Self>:
    EuclidOps<Rhs> + FieldOps<Rhs> + Rem<Rhs, Output = Self> + DivRem<Rhs, Output = Self>
{
}
impl<Rhs, T: EuclidOps<Rhs> + FieldOps<Rhs> + Rem<Rhs, Output = Self> + DivRem<Rhs, Output = Self>>
    ArithOps<Rhs> for T
{
}

/// Simultaneously computes the quotient and remainder of `self` divided by
/// `other`.
///
/// Returns `(self / other, self % other)`.
pub trait DivRem<Rhs> {
    /// The resulting type after applying the operation.
    type Output;

    /// Simultaneously computes the quotient and remainder of `self` divided by
    /// `other`.
    fn div_rem(self, other: Rhs) -> (Self::Output, Self::Output);
}

impl_simple_trait_as_trait!(DivRem<Object<B>>, (DivRem<B, Output = B>); [Object]; {
    type Output = Self;

    #[inline(always)]
    fn div_rem(self, other: Self) -> (Self::Output, Self::Output) {
        let (a, b) = <B as DivRem<B>>::div_rem(self.0, other.0);

        (Self(a), Self(b))
    }

});

impl_simple_trait_as_trait!(
    DivRem<NanminOrdered<B>>,
    (DivRem<B, Output = B>);
    [NanminOrdered];
    {
        type Output = Self;

        #[inline(always)]
        fn div_rem(self, other: Self) -> (Self::Output, Self::Output) {
            let (a, b) = <B as DivRem<B>>::div_rem(self.0, other.0);

            (Self(a), Self(b))
        }
    }
);

impl_simple_trait_as_trait!(
    DivRem<NanmaxOrdered<B>>,
    (DivRem<B, Output = B>);
    [NanmaxOrdered];
    {
        type Output = Self;

        #[inline(always)]
        fn div_rem(self, other: Self) -> (Self::Output, Self::Output) {
            let (a, b) = <B as DivRem<B>>::div_rem(self.0, other.0);

            (Self(a), Self(b))
        }
    }
);

impl_simple_trait_as_inherent!((DivRem<B, Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Simultaneously computes the quotient and remainder of `self` divided by
    /// `other`.
    #[inline(always)]
    pub fn div_rem(self, other: Self) -> (Self, Self) {
        let (a, b) = <B as DivRem<B>>::div_rem(self.0, other.0);

        (Self(a), Self(b))
    }

});

/// Kit of Euclidean division operations.
pub trait EuclidOps<Rhs>: DivEuclid<Rhs> + RemEuclid<Rhs> + DivRemEuclid<Rhs> {}
impl<Rhs, T: DivEuclid<Rhs> + RemEuclid<Rhs> + DivRemEuclid<Rhs>> EuclidOps<Rhs> for T {}

/// Calculates the quotient of Euclidean division of `self` by `other`.
///
/// This computes the integer `q` such that `self = q * other + r`, with
/// `r = self.rem_euclid(other)` and `0 <= r < abs(other)`.
///
/// In other words, the result is `self / other` rounded to the integer `q`
/// such that `self >= q * other`.
/// If `self > 0`, this is equal to rounding towards zero (the default in Rust);
/// if `self < 0`, this is equal to rounding away from zero (towards +/- infinity).
/// If `other > 0`, this is equal to rounding towards -infinity;
/// if `other < 0`, this is equal to rounding towards +infinity.
///
/// # Panics
///
/// This function will panic if `other` is zero or if `self` is `Self::MIN`
/// and `other` is -1. This behavior is not affected by the `overflow-checks` flag.
pub trait DivEuclid<Rhs = Self> {
    /// The resulting type after applying the operation.
    type Output;

    /// Calculates the quotient of Euclidean division of `self` by `other`.
    fn div_euclid(self, other: Rhs) -> Self::Output;
}

impl_simple_trait_as_trait!(DivEuclid, (DivEuclid<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn div_euclid(self, other: Self) -> Self::Output {
        Self(<B as DivEuclid>::div_euclid(self.0, other.0))
    }

});

impl_simple_trait_as_inherent!((DivEuclid<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Calculates the quotient of Euclidean division of `self` by `other`.
    #[inline(always)]
    pub fn div_euclid(self, other: Self) -> Self {
        Self(<B as DivEuclid>::div_euclid(self.0, other.0))
    }

});

/// Calculates the quotient of Euclidean division of `self` by `other`,
/// writing the result back to `self`.
///
/// See [`DivEuclid::div_euclid`] for details.
pub trait DivEuclidAssign<Rhs = Self> {
    /// Calculates the quotient of Euclidean division of `self` by `other`,
    /// writing the result back to `self`.
    fn div_euclid_assign(&mut self, other: Rhs);
}

impl_simple_trait_as_trait!(DivEuclidAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn div_euclid_assign(&mut self, other: Self) {
        <B as DivEuclidAssign>::div_euclid_assign(&mut self.0, other.0)
    }

});

impl_simple_trait_as_inherent!(DivEuclidAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Calculates the quotient of Euclidean division of `self` by `other`,
    /// writing the result back to `self`.
    #[inline(always)]
    pub fn div_euclid_assign(&mut self, other: Self) {
        <B as DivEuclidAssign>::div_euclid_assign(&mut self.0, other.0)
    }

});

/// Calculates the least nonnegative remainder of `self` when
/// divided by `other`.
///
/// This is done as if by the Euclidean division algorithm -- given
/// `r = self.rem_euclid(other)`, the result satisfies
/// `self = other * self.div_euclid(other) + r` and `0 <= r < abs(other)`.
///
/// # Panics
///
/// This function will panic if `other` is zero or if `self` is `Self::MIN`
/// and `other` is -1. This behavior is not affected by the `overflow-checks` flag.
pub trait RemEuclid<Rhs = Self> {
    /// The resulting type after applying the operation.
    type Output;

    /// Calculates the least nonnegative remainder of `self` when
    /// divided by `other`.
    fn rem_euclid(self, other: Rhs) -> Self::Output;
}

impl_simple_trait_as_trait!(RemEuclid, (RemEuclid<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn rem_euclid(self, other: Self) -> Self::Output {
        Self(<B as RemEuclid>::rem_euclid(self.0, other.0))
    }

});

impl_simple_trait_as_inherent!((RemEuclid<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Calculates the least nonnegative remainder of `self` when
    /// divided by `other`.
    #[inline(always)]
    pub fn rem_euclid(self, other: Self) -> Self {
        Self(<B as RemEuclid>::rem_euclid(self.0, other.0))
    }

});

/// Calculates the least nonnegative remainder of `self` when divided by
/// `other`, writing the result back to `self`.
///
/// See [`RemEuclid::rem_euclid`] for details.
pub trait RemEuclidAssign<Rhs = Self> {
    /// Calculates the least nonnegative remainder of `self` when divided by
    /// `other`, writing the result back to `self`.
    fn rem_euclid_assign(&mut self, other: Rhs);
}

impl_simple_trait_as_trait!(RemEuclidAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn rem_euclid_assign(&mut self, other: Self) {
        <B as RemEuclidAssign>::rem_euclid_assign(&mut self.0, other.0)
    }

});

impl_simple_trait_as_inherent!(RemEuclidAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Calculates the least nonnegative remainder of `self` when divided by
    /// `other`, writing the result back to `self`.
    #[inline(always)]
    pub fn rem_euclid_assign(&mut self, other: Self) {
        <B as RemEuclidAssign>::rem_euclid_assign(&mut self.0, other.0)
    }

});

/// Simultaneously computes the Euclidean quotient and remainder of `self`
/// divided by `other`.
///
/// Returns `(self.div_euclid(other), self.rem_euclid(other))`.
pub trait DivRemEuclid<Rhs = Self> {
    /// The resulting type after applying the operation.
    type Output;

    /// Simultaneously computes the Euclidean quotient and remainder of `self`
    /// divided by `other`.
    fn div_rem_euclid(self, other: Rhs) -> (Self::Output, Self::Output);
}

impl_simple_trait_as_trait!(DivRemEuclid, (DivRemEuclid<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn div_rem_euclid(self, other: Self) -> (Self::Output, Self::Output) {
        let (a, b) = <B as DivRemEuclid>::div_rem_euclid(self.0, other.0);

        (Self(a), Self(b))
    }

});

impl_simple_trait_as_inherent!((DivRemEuclid<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Simultaneously computes the Euclidean quotient and remainder of `self`
    /// divided by `other`.
    #[inline(always)]
    pub fn div_rem_euclid(self, other: Self) -> (Self, Self) {
        let (a, b) = <B as DivRemEuclid>::div_rem_euclid(self.0, other.0);

        (Self(a), Self(b))
    }

});

/// Kit of arithmetic assignment operations.
pub trait ArithAssignOps<Rhs = Self>: FieldAssignOps<Rhs> + RemAssign<Rhs> {}
impl<Rhs, T: FieldAssignOps<Rhs> + RemAssign<Rhs>> ArithAssignOps<Rhs> for T {}

/// Kit of field operations (ring operations plus division).
pub trait FieldOps<Rhs = Self>:
    RingOps<Rhs> + Div<Rhs, Output = Self> + Rcp<Output = Self>
{
}
impl<Rhs, T: RingOps<Rhs> + Div<Rhs, Output = Self> + Rcp<Output = Self>> FieldOps<Rhs> for T {}

/// Reciprocal, also known as multiplicative inverse. Computes `1 / self`
/// (`= self^-1`).
pub trait Rcp {
    /// The resulting type after applying the operation.
    type Output;

    /// Reciprocal, also known as multiplicative inverse. Computes `1 / self`
    /// (`= self^-1`).
    fn rcp(self) -> Self::Output;
}

impl_simple_trait_as_trait!(Rcp, (Rcp<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = Self;

    #[inline(always)]
    fn rcp(self) -> Self::Output {
        Self(<B as Rcp>::rcp(self.0))
    }

});

impl_simple_trait_as_inherent!((Rcp<Output = B>); [Object, NanminOrdered, NanmaxOrdered]; {
    /// Reciprocal, also known as the multiplicative inverse. Computes `1 / self` (`= self^-1`).
    #[inline(always)]
    pub fn rcp(self) -> Self {
        Self(<B as Rcp>::rcp(self.0))
    }

});

/// Kit of field assignment operations.
pub trait FieldAssignOps<Rhs = Self>: RingAssignOps<Rhs> + DivAssign<Rhs> + RcpAssign {}
impl<Rhs, T: RingAssignOps<Rhs> + DivAssign<Rhs> + RcpAssign> FieldAssignOps<Rhs> for T {}

/// Computes reciprocal of `self` in place.
pub trait RcpAssign {
    /// Computes reciprocal of `self` in place.
    fn rcp_assign(&mut self);
}

impl_simple_trait_as_trait!(RcpAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn rcp_assign(&mut self) {
        <B as RcpAssign>::rcp_assign(&mut self.0)
    }

});

impl_simple_trait_as_inherent!(RcpAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Computes reciprocal of `self` in place.
    #[inline(always)]
    pub fn rcp_assign(&mut self) {
        <B as RcpAssign>::rcp_assign(&mut self.0)
    }

});

/// Kit of ring operations (addition, subtraction, multiplication, and negation).
pub trait RingOps<Rhs = Self>: AddGroupOps<Rhs> + Mul<Rhs, Output = Self> {}
impl<Rhs, T: AddGroupOps<Rhs> + Mul<Rhs, Output = Self>> RingOps<Rhs> for T {}

/// Kit of additive group operations (addition, subtraction, and negation).
pub trait AddGroupOps<Rhs = Self>:
    Add<Rhs, Output = Self> + Sub<Rhs, Output = Self> + Neg<Output = Self>
{
}
impl<Rhs, T: Add<Rhs, Output = Self> + Sub<Rhs, Output = Self> + Neg<Output = Self>>
    AddGroupOps<Rhs> for T
{
}

/// Kit of ring assignment operations.
pub trait RingAssignOps<Rhs = Self>:
    AddAssign<Rhs> + SubAssign<Rhs> + MulAssign<Rhs> + NegAssign
{
}
impl<Rhs, T: AddAssign<Rhs> + SubAssign<Rhs> + MulAssign<Rhs> + NegAssign> RingAssignOps<Rhs>
    for T
{
}

/// Negates `self` in place.
pub trait NegAssign {
    /// Negates `self` in place.
    fn neg_assign(&mut self);
}

impl_simple_trait_as_trait!(NegAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    #[inline(always)]
    fn neg_assign(&mut self) {
        <B as NegAssign>::neg_assign(&mut self.0)
    }

});

impl_simple_trait_as_inherent!(NegAssign; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Negates `self` in place.
    #[inline(always)]
    pub fn neg_assign(&mut self) {
        <B as NegAssign>::neg_assign(&mut self.0)
    }

});

macro_rules! impl_euclid_traits {
    ($ty:ty, $div_euclid:expr, $rem_euclid:expr) => {
        impl DivEuclid<$ty> for $ty {
            type Output = $ty;

            #[inline]
            fn div_euclid(self, other: $ty) -> Self::Output {
                ($div_euclid)(self, other)
            }
        }

        impl DivEuclidAssign<$ty> for $ty {
            #[inline]
            fn div_euclid_assign(&mut self, other: $ty) {
                *self = ($div_euclid)(*self, other);
            }
        }

        impl RemEuclid<$ty> for $ty {
            type Output = $ty;

            #[inline]
            fn rem_euclid(self, other: $ty) -> Self::Output {
                ($rem_euclid)(self, other)
            }
        }

        impl RemEuclidAssign<$ty> for $ty {
            #[inline]
            fn rem_euclid_assign(&mut self, other: $ty) {
                *self = ($rem_euclid)(*self, other);
            }
        }

        impl DivRemEuclid<$ty> for $ty {
            type Output = $ty;

            #[inline]
            fn div_rem_euclid(self, other: $ty) -> (Self::Output, Self::Output) {
                (($div_euclid)(self, other), ($rem_euclid)(self, other))
            }
        }
    };
}

macro_rules! impl_div_rem_trait {
    ($($ty:ty),*) => {
        $(
            impl DivRem<$ty> for $ty {
                type Output = $ty;

                #[inline]
                fn div_rem(self, other: $ty) -> (Self::Output, Self::Output) {
                    (
                        <$ty>::div(self, other),
                        <$ty>::rem(self, other),
                    )
                }
            }
        )*
    };
}

macro_rules! impl_mul_add_trait {
    ($($ty:ty),*) => {
        $(
            impl MulAdd<$ty, $ty> for $ty {
                type Output = $ty;

                #[inline]
                fn mul_add(self, a: $ty, b: $ty) -> Self::Output {
                    (self * a) + b
                }
            }

            impl MulAddAssign<$ty, $ty> for $ty {
                #[inline]
                fn mul_add_assign(&mut self, a: $ty, b: $ty) {
                    *self = MulAdd::mul_add(*self, a, b);
                }
            }
        )*
    };
}

macro_rules! impl_neg_assign_trait {
    ($($ty:ty),*) => {
        $(
            impl NegAssign for $ty {
                #[inline]
                fn neg_assign(&mut self) {
                    *self = Neg::neg(*self);
                }
            }
        )*
    };
}

macro_rules! impl_rcp_trait {
    ($($ty:ty),*) => {
        $(
            impl Rcp for $ty {
                type Output = $ty;

                #[inline]
                fn rcp(self) -> Self::Output {
                    <$ty as crate::elem::FnOne>::one() / self
                }
            }
        )*
    };
}

macro_rules! impl_rcp_assign_trait {
    ($($ty:ty),*) => {
        $(
            impl RcpAssign for $ty {
                #[inline]
                fn rcp_assign(&mut self) {
                    *self = Rcp::rcp(*self);
                }
            }
        )*
    };
}

macro_rules! impl_plain_arith_traits_for_signed_ints {
    (no_euclid: $ty:ty $(, $rest:ident)*) => {
        impl_div_rem_trait!($ty);
        impl_mul_add_trait!($ty);
        impl_neg_assign_trait!($ty);
        impl_rcp_trait!($ty);
        impl_rcp_assign_trait!($ty);
    };
    ($ty:ty $(, $rest:ident)*) => {
        impl_div_rem_trait!($ty);
        impl_euclid_traits!($ty, <$ty>::div_euclid, <$ty>::rem_euclid);
        impl_mul_add_trait!($ty);
        impl_neg_assign_trait!($ty);
        impl_rcp_trait!($ty);
        impl_rcp_assign_trait!($ty);
    };
}

macro_rules! impl_plain_arith_traits_for_unsigned_ints {
    (no_euclid: $ty:ty $(, $rest:ident)*) => {
        impl_div_rem_trait!($ty);
        impl_mul_add_trait!($ty);
        impl_rcp_trait!($ty);
        impl_rcp_assign_trait!($ty);
    };
    ($ty:ty $(, $rest:ident)*) => {
        impl_div_rem_trait!($ty);
        impl_euclid_traits!($ty, <$ty>::div_euclid, <$ty>::rem_euclid);
        impl_mul_add_trait!($ty);
        impl_rcp_trait!($ty);
        impl_rcp_assign_trait!($ty);
    };
}

macro_rules! impl_plain_arith_traits_for_floats {
    (no_euclid: $($ty:ty),*) => {
        impl_div_rem_trait!($($ty),*);
        impl_neg_assign_trait!($($ty),*);
        impl_rcp_trait!($($ty),*);
        impl_rcp_assign_trait!($($ty),*);
    };
    ($($ty:ty),*) => {
        impl_div_rem_trait!($($ty),*);
        $(
            #[cfg(feature = "std")]
            impl_euclid_traits!($ty, <$ty>::div_euclid, <$ty>::rem_euclid);
        )*
        impl_neg_assign_trait!($($ty),*);
        impl_rcp_trait!($($ty),*);
        impl_rcp_assign_trait!($($ty),*);
    };
}

for_all_signed_ints!(impl_plain_arith_traits_for_signed_ints, no_euclid:);
for_all_unsigned_ints!(impl_plain_arith_traits_for_unsigned_ints, no_euclid:);
impl_plain_arith_traits_for_floats!(f32, f64);

#[cfg(all(not(feature = "std"), feature = "libm"))]
#[inline]
fn libm_div_euclid_f32(this: f32, other: f32) -> f32 {
    let q = libm::truncf(this / other);

    if (this % other) < 0.0 {
        return if other > 0.0 { q - 1.0 } else { q + 1.0 };
    }

    q
}

#[cfg(all(not(feature = "std"), feature = "libm"))]
#[inline]
fn libm_rem_euclid_f32(this: f32, other: f32) -> f32 {
    let r = this % other;

    if r < 0.0 { r + libm::fabsf(other) } else { r }
}

#[cfg(all(not(feature = "std"), feature = "libm"))]
#[inline]
fn libm_div_euclid_f64(this: f64, other: f64) -> f64 {
    let q = libm::trunc(this / other);

    if (this % other) < 0.0 {
        return if other > 0.0 { q - 1.0 } else { q + 1.0 };
    }

    q
}

#[cfg(all(not(feature = "std"), feature = "libm"))]
#[inline]
fn libm_rem_euclid_f64(this: f64, other: f64) -> f64 {
    let r = this % other;

    if r < 0.0 { r + libm::fabs(other) } else { r }
}

#[cfg(all(not(feature = "std"), feature = "libm"))]
impl_euclid_traits!(f32, libm_div_euclid_f32, libm_rem_euclid_f32);
#[cfg(all(not(feature = "std"), feature = "libm"))]
impl_euclid_traits!(f64, libm_div_euclid_f64, libm_rem_euclid_f64);

#[cfg(any(feature = "std", feature = "libm"))]
macro_rules! impl_mul_add_for_float {
    ($ty:ty, $fma:path) => {
        impl MulAdd<$ty, $ty> for $ty {
            type Output = $ty;

            #[inline]
            fn mul_add(self, a: $ty, b: $ty) -> Self::Output {
                $fma(self, a, b)
            }
        }

        impl MulAddAssign<$ty, $ty> for $ty {
            #[inline]
            fn mul_add_assign(&mut self, a: $ty, b: $ty) {
                *self = MulAdd::mul_add(*self, a, b);
            }
        }
    };
}

#[cfg(feature = "std")]
impl_mul_add_for_float!(f32, f32::mul_add);
#[cfg(feature = "std")]
impl_mul_add_for_float!(f64, f64::mul_add);
#[cfg(all(not(feature = "std"), feature = "libm"))]
impl_mul_add_for_float!(f32, libm::fmaf);
#[cfg(all(not(feature = "std"), feature = "libm"))]
impl_mul_add_for_float!(f64, libm::fma);

#[cfg(all(not(feature = "std"), not(feature = "libm")))]
macro_rules! impl_unfused_mul_add_for_floats {
    ($($ty:ty),*) => {
        $(
            impl MulAdd<$ty, $ty> for $ty {
                type Output = $ty;

                #[inline]
                fn mul_add(self, a: $ty, b: $ty) -> Self::Output {
                    (self * a) + b
                }
            }

            impl MulAddAssign<$ty, $ty> for $ty {
                #[inline]
                fn mul_add_assign(&mut self, a: $ty, b: $ty) {
                    *self = MulAdd::mul_add(*self, a, b);
                }
            }
        )*
    };
}

#[cfg(all(not(feature = "std"), not(feature = "libm")))]
impl_unfused_mul_add_for_floats!(f32, f64);

macro_rules! test_plain_arith_traits_int_nonnegative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::elem::*;
            use crate::ops::*;
            use crate::types::Object;

            #[test]
            fn test_div_rem() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let four = two + two;
                let five = four + one;

                assert_eq!(DivRem::div_rem(four, two), (two, zero));
                assert_eq!(DivRem::div_rem(five, two), (two, one));
                assert_eq!(DivRem::div_rem(three, two), (one, one));

                assert_eq!(Object::new(five).div_rem(Object::new(two)), {
                    let (a, b) = DivRem::div_rem(five, two);

                    (Object::new(a), Object::new(b))
                });
            }

            #[test]
            fn test_div_euclid() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let four = two + two;
                let five = four + one;

                assert_eq!(DivEuclid::div_euclid(four, two), two);
                assert_eq!(DivEuclid::div_euclid(five, two), two);
                assert_eq!(DivEuclid::div_euclid(three, two), one);

                assert_eq!(
                    Object::new(five).div_euclid(Object::new(two)),
                    Object::new(DivEuclid::div_euclid(five, two))
                );
            }

            #[test]
            fn test_rem_euclid() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let four = two + two;
                let five = four + one;

                assert_eq!(RemEuclid::rem_euclid(four, two), zero);
                assert_eq!(RemEuclid::rem_euclid(five, two), one);
                assert_eq!(RemEuclid::rem_euclid(three, two), one);
                assert_eq!(
                    Object::new(five).rem_euclid(Object::new(two)),
                    Object::new(RemEuclid::rem_euclid(five, two))
                );
            }

            #[test]
            fn test_div_rem_euclid() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;
                let five = four + one;

                assert_eq!(DivRemEuclid::div_rem_euclid(five, two), (two, one));
                assert_eq!(DivRemEuclid::div_rem_euclid(four, two), (two, zero));
                assert_eq!(Object::new(five).div_rem_euclid(Object::new(two)), {
                    let (a, b) = DivRemEuclid::div_rem_euclid(five, two);

                    (Object::new(a), Object::new(b))
                });
            }

            #[test]
            fn test_div_euclid_assign() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let five = two + two + one;
                let mut value = five;

                DivEuclidAssign::div_euclid_assign(&mut value, two);

                assert_eq!(value, two);
                let mut object_value = Object::new(five);

                object_value.div_euclid_assign(Object::new(two));

                assert_eq!(object_value, Object::new(two));
            }

            #[test]
            fn test_rem_euclid_assign() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let five = two + two + one;
                let mut value = five;

                RemEuclidAssign::rem_euclid_assign(&mut value, two);

                assert_eq!(value, one);
                let mut object_value = Object::new(five);

                object_value.rem_euclid_assign(Object::new(two));

                assert_eq!(object_value, Object::new(one));
            }

            #[test]
            fn test_mul_add() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert_eq!(MulAdd::mul_add(two, two, zero), four);
                assert_eq!(MulAdd::mul_add(one, one, one), two);
                assert_eq!(MulAdd::mul_add(two, one, two), four);
                assert_eq!(
                    Object::new(two).mul_add(Object::new(one), Object::new(two)),
                    Object::new(MulAdd::mul_add(two, one, two))
                );
            }

            #[test]
            fn test_mul_add_assign() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;
                let mut value = two;

                MulAddAssign::mul_add_assign(&mut value, one, two);

                assert_eq!(value, four);
                let mut object_value = Object::new(two);

                object_value.mul_add_assign(Object::new(one), Object::new(two));

                assert_eq!(object_value, Object::new(four));
            }

            #[test]
            fn test_rcp() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;

                assert_eq!(Rcp::rcp(one), one);
                assert_eq!(Rcp::rcp(two), zero);
                assert_eq!(Object::new(two).rcp(), Object::new(Rcp::rcp(two)));
            }

            #[test]
            fn test_rcp_assign() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let zero = <$ty as AssocConstZero>::ZERO;
                let mut value = two;

                RcpAssign::rcp_assign(&mut value);

                assert_eq!(value, zero);

                let mut object_value = Object::new(one);

                object_value.rcp_assign();

                assert_eq!(object_value, Object::new(one));
            }
        }
    };
}

macro_rules! test_plain_arith_traits_int_negative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::elem::*;
            use crate::ops::*;
            use crate::types::Object;

            #[test]
            fn test_div_rem() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;
                let five = four + one;

                assert_eq!(DivRem::div_rem(-five, two), (-two, -one));
                assert_eq!(DivRem::div_rem(-four, two), (-two, zero));
                assert_eq!(Object::new(five).div_rem(Object::new(two)), {
                    let (a, b) = DivRem::div_rem(five, two);

                    (Object::new(a), Object::new(b))
                });
            }

            #[test]
            fn test_div_euclid() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let five = two + two + one;

                assert_eq!(DivEuclid::div_euclid(-five, two), -three);
                assert_eq!(DivEuclid::div_euclid(-five, -two), three);
                assert_eq!(
                    Object::new(five).div_euclid(Object::new(two)),
                    Object::new(DivEuclid::div_euclid(five, two))
                );
            }

            #[test]
            fn test_rem_euclid() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;
                let five = four + one;

                assert_eq!(RemEuclid::rem_euclid(-five, two), one);
                assert_eq!(RemEuclid::rem_euclid(-four, two), zero);
                assert_eq!(
                    Object::new(five).rem_euclid(Object::new(two)),
                    Object::new(RemEuclid::rem_euclid(five, two))
                );
            }

            #[test]
            fn test_div_rem_euclid() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let five = two + two + one;

                assert_eq!(DivRemEuclid::div_rem_euclid(-five, two), (-three, one));
                assert_eq!(Object::new(five).div_rem_euclid(Object::new(two)), {
                    let (a, b) = DivRemEuclid::div_rem_euclid(five, two);

                    (Object::new(a), Object::new(b))
                });
            }

            #[test]
            fn test_neg_assign() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let mut value = one;

                NegAssign::neg_assign(&mut value);
                assert_eq!(value, -one);

                NegAssign::neg_assign(&mut value);
                assert_eq!(value, one);

                let mut zero_value = zero;
                NegAssign::neg_assign(&mut zero_value);
                assert_eq!(zero_value, zero);
                let mut object_value = Object::new(one);

                object_value.neg_assign();

                assert_eq!(object_value, Object::new(-one));
            }
        }
    };
}

macro_rules! test_plain_arith_traits_float_nonnegative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::elem::*;
            use crate::ops::*;
            use crate::types::Object;

            #[test]
            fn test_div_rem() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert_eq!(DivRem::div_rem(four, two), (two, zero));
                assert_eq!(DivRem::div_rem(two, one), (two, zero));
                assert_eq!(Object::new(four).div_rem(Object::new(two)), {
                    let (a, b) = DivRem::div_rem(four, two);

                    (Object::new(a), Object::new(b))
                });
            }

            #[cfg(any(feature = "std", feature = "libm"))]
            #[test]
            fn test_div_euclid() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let four = two + two;
                let five = four + one;

                assert_eq!(DivEuclid::div_euclid(four, two), two);
                assert_eq!(DivEuclid::div_euclid(five, two), two);
                assert_eq!(DivEuclid::div_euclid(three, two), one);
                assert_eq!(
                    Object::new(five).div_euclid(Object::new(two)),
                    Object::new(DivEuclid::div_euclid(five, two))
                );
            }

            #[cfg(any(feature = "std", feature = "libm"))]
            #[test]
            fn test_rem_euclid() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let four = two + two;
                let five = four + one;

                assert_eq!(RemEuclid::rem_euclid(four, two), zero);
                assert_eq!(RemEuclid::rem_euclid(five, two), one);
                assert_eq!(RemEuclid::rem_euclid(three, two), one);
                assert_eq!(
                    Object::new(five).rem_euclid(Object::new(two)),
                    Object::new(RemEuclid::rem_euclid(five, two))
                );
            }

            #[cfg(any(feature = "std", feature = "libm"))]
            #[test]
            fn test_div_rem_euclid() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;
                let five = four + one;

                assert_eq!(DivRemEuclid::div_rem_euclid(five, two), (two, one));
                assert_eq!(DivRemEuclid::div_rem_euclid(four, two), (two, zero));
                assert_eq!(Object::new(five).div_rem_euclid(Object::new(two)), {
                    let (a, b) = DivRemEuclid::div_rem_euclid(five, two);

                    (Object::new(a), Object::new(b))
                });
            }

            #[test]
            fn test_rcp() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let half = one / two;

                assert_eq!(Rcp::rcp(two), half);
                assert_eq!(Rcp::rcp(half), two);
                assert_eq!(Object::new(two).rcp(), Object::new(Rcp::rcp(two)));
            }

            #[test]
            fn test_rcp_assign() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let half = one / two;
                let mut value = two;

                RcpAssign::rcp_assign(&mut value);

                assert_eq!(value, half);

                let mut object_value = Object::new(two);

                object_value.rcp_assign();

                assert_eq!(object_value, Object::new(half));
            }

            #[cfg(any(feature = "std", feature = "libm"))]
            #[test]
            fn test_div_euclid_assign() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let five = two + two + one;
                let mut value = five;

                DivEuclidAssign::div_euclid_assign(&mut value, two);

                assert_eq!(value, two);
                let mut object_value = Object::new(five);

                object_value.div_euclid_assign(Object::new(two));

                assert_eq!(object_value, Object::new(two));
            }

            #[cfg(any(feature = "std", feature = "libm"))]
            #[test]
            fn test_rem_euclid_assign() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let five = two + two + one;
                let mut value = five;

                RemEuclidAssign::rem_euclid_assign(&mut value, two);

                assert_eq!(value, one);
                let mut object_value = Object::new(five);

                object_value.rem_euclid_assign(Object::new(two));

                assert_eq!(object_value, Object::new(one));
            }

            #[test]
            fn test_mul_add() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert_eq!(MulAdd::mul_add(two, two, zero), four);
                assert_eq!(MulAdd::mul_add(one, one, one), two);
                assert_eq!(MulAdd::mul_add(two, one, two), four);
                assert_eq!(
                    Object::new(two).mul_add(Object::new(one), Object::new(two)),
                    Object::new(MulAdd::mul_add(two, one, two))
                );
            }

            #[test]
            fn test_mul_add_assign() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;
                let mut value = two;

                MulAddAssign::mul_add_assign(&mut value, one, two);
                assert_eq!(value, four);
                let mut object_value = Object::new(two);

                object_value.mul_add_assign(Object::new(one), Object::new(two));

                assert_eq!(object_value, Object::new(four));
            }
        }
    };
}

macro_rules! test_plain_arith_traits_float_negative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::elem::*;
            use crate::ops::*;
            use crate::types::Object;

            #[test]
            fn test_div_rem() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert_eq!(DivRem::div_rem(-four, two), (-two, zero));
                assert_eq!(DivRem::div_rem(-two, one), (-two, zero));
                assert_eq!(Object::new(four).div_rem(Object::new(two)), {
                    let (a, b) = DivRem::div_rem(four, two);

                    (Object::new(a), Object::new(b))
                });
            }

            #[cfg(any(feature = "std", feature = "libm"))]
            #[test]
            fn test_div_euclid() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let five = two + two + one;

                assert_eq!(DivEuclid::div_euclid(-five, two), -three);
                assert_eq!(DivEuclid::div_euclid(-five, -two), three);
                assert_eq!(
                    Object::new(five).div_euclid(Object::new(two)),
                    Object::new(DivEuclid::div_euclid(five, two))
                );
            }

            #[cfg(any(feature = "std", feature = "libm"))]
            #[test]
            fn test_rem_euclid() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;
                let five = four + one;

                assert_eq!(RemEuclid::rem_euclid(-five, two), one);
                assert_eq!(RemEuclid::rem_euclid(-four, two), zero);
                assert_eq!(
                    Object::new(five).rem_euclid(Object::new(two)),
                    Object::new(RemEuclid::rem_euclid(five, two))
                );
            }

            #[cfg(any(feature = "std", feature = "libm"))]
            #[test]
            fn test_div_rem_euclid() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let three = two + one;
                let five = two + two + one;

                assert_eq!(DivRemEuclid::div_rem_euclid(-five, two), (-three, one));
                assert_eq!(Object::new(five).div_rem_euclid(Object::new(two)), {
                    let (a, b) = DivRemEuclid::div_rem_euclid(five, two);

                    (Object::new(a), Object::new(b))
                });
            }

            #[test]
            fn test_neg_assign() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let mut value = one;

                NegAssign::neg_assign(&mut value);
                assert_eq!(value, -one);

                NegAssign::neg_assign(&mut value);
                assert_eq!(value, one);

                let mut zero_value = zero;
                NegAssign::neg_assign(&mut zero_value);
                assert_eq!(zero_value, zero);
                let mut object_value = Object::new(one);

                object_value.neg_assign();

                assert_eq!(object_value, Object::new(-one));
            }
        }
    };
}

for_signed_ints!(
    test_plain_arith_traits_int_nonnegative; test_plain_arith_traits_int_negative
);
for_unsigned_ints!(test_plain_arith_traits_int_nonnegative);

test_plain_arith_traits_float_nonnegative!(f32, f32_nonnegative_tests);
test_plain_arith_traits_float_negative!(f32, f32_negative_tests);
test_plain_arith_traits_float_nonnegative!(f64, f64_nonnegative_tests);
test_plain_arith_traits_float_negative!(f64, f64_negative_tests);

// TODO?: Tests for `Wrapping` and `Saturating`?

// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A two-dimensional vector, with arbitrary numeric type as field.

use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::{
    convert::CastFrom,
    elem::{AssocConstOne, AssocConstZero, FnOne, FnZero},
    fns::{IsOne, IsZero, Mag, SqrMag, Sqrt},
    ops::{CheckedAdd, CheckedDiv, CheckedNeg, CheckedSub, NegAssign},
};

/// A two-dimensional vector, with arbitrary numeric type as field.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, PartialOrd, Ord)]
pub struct Vector2<T> {
    /// The X (horizontal) coordinate (aka. the abscissa).
    pub x: T,
    /// The Y (vertical) coordinate (aka. the ordinate).
    pub y: T,
}

impl<T: AssocConstZero<Value = T>> AssocConstZero for Vector2<T> {
    type Value = Self;

    const ZERO: Self::Value = Self {
        x: <T as AssocConstZero>::ZERO,
        y: <T as AssocConstZero>::ZERO,
    };
}

impl<T: FnZero> FnZero for Vector2<T> {
    fn zero() -> Self {
        Self {
            x: T::zero(),
            y: T::zero(),
        }
    }
}

impl<T: IsZero> IsZero for Vector2<T> {
    fn is_zero(self) -> bool {
        self.x.is_zero() && self.y.is_zero()
    }
}

impl<T: AssocConstOne<Value = T>> AssocConstOne for Vector2<T> {
    type Value = Self;

    const ONE: Self::Value = Self {
        x: <T as AssocConstOne>::ONE,
        y: <T as AssocConstOne>::ONE,
    };
}

impl<T: FnOne> FnOne for Vector2<T> {
    fn one() -> Self {
        Self {
            x: T::one(),
            y: T::one(),
        }
    }
}

impl<T: IsOne> IsOne for Vector2<T> {
    fn is_one(self) -> bool {
        self.x.is_one() && self.y.is_one()
    }
}

impl<T: Add<Output = T> + Clone + Mul<Output = T>> SqrMag for Vector2<T> {
    type Output = T;

    #[inline]
    fn sqr_mag(self) -> T {
        Vector2::sqr_mag(self)
    }
}

impl<T: Add<Output = T> + Clone + Mul<Output = T>> Vector2<T> {
    /// Returns the squared magnitude of the vector.
    #[inline]
    pub fn sqr_mag(self) -> T {
        self.x.clone() * self.x + self.y.clone() * self.y
    }
}

impl<T: Add<Output = T> + Clone + Mul<Output = T> + Sqrt<Output = T>> Mag for Vector2<T> {
    type Output = T;

    #[inline]
    fn mag(self) -> T {
        Vector2::mag(self)
    }
}

impl<T: Add<Output = T> + Clone + Mul<Output = T> + Sqrt> Vector2<T> {
    /// Returns the magnitude (i.e., the L2 norm) of the vector.
    #[inline]
    pub fn mag(self) -> <T as Sqrt>::Output {
        (self.x.clone() * self.x + self.y.clone() * self.y).sqrt()
    }
}

impl<T: Add<Output = T> + Mul<Output = T>> Vector2<T> {
    /// Returns the dot product of two 2D vectors.
    ///
    /// `perp_dot = x1 * y1 + x2 * y2`
    #[inline]
    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y
    }
}

impl<T: Sub<Output = T> + Mul<Output = T>> Vector2<T> {
    /// Returns the perp dot product of two 2D vectors.
    ///
    /// This is equal to `x1 * y2 - y1 * x2`.
    ///
    /// If you want to calculate the perp dot product on differences between
    /// three consecutive vectors (a common operation), you can use [`tpdp()`]
    /// instead.
    #[inline]
    pub fn perp_dot(self, other: Self) -> T {
        self.x * other.y - self.y * other.x
    }
}

impl<T: Clone + Sub<Output = T> + Mul<Output = T>> Vector2<T> {
    /// Perp dot product of the vectors `v1 - v0` and `v2 - v0`.
    ///
    /// `tpdp` stands for "Ternary Perp Dot Product".
    #[inline]
    pub fn tpdp(v0: Self, v1: Self, v2: Self) -> T {
        (v1 - v0.clone()).perp_dot(v2 - v0)
    }
}

impl<T: Add<Output = T>> Add for Vector2<T> {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<T: Add<Output = T> + Clone> AddAssign for Vector2<T> {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = self.clone() + rhs
    }
}

impl<T: CheckedAdd<Output = T>> CheckedAdd for Vector2<T> {
    type Output = Self;

    #[inline]
    fn checked_add(self, rhs: Self) -> Option<Self> {
        Some(Self {
            x: self.x.checked_add(rhs.x)?,
            y: self.y.checked_add(rhs.y)?,
        })
    }
}

impl<T: Sub<Output = T>> Sub for Vector2<T> {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<T: Sub<Output = T> + Clone> SubAssign for Vector2<T> {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self = self.clone() - rhs
    }
}

impl<T: CheckedSub<Output = T>> CheckedSub for Vector2<T> {
    type Output = Self;

    #[inline]
    fn checked_sub(self, rhs: Self) -> Option<Self> {
        Some(Self {
            x: self.x.checked_sub(rhs.x)?,
            y: self.y.checked_sub(rhs.y)?,
        })
    }
}

impl<T: Clone + Mul<Output = T>> Mul<T> for Vector2<T> {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: T) -> Self {
        Self {
            x: self.x * rhs.clone(),
            y: self.y * rhs,
        }
    }
}

impl<T: Clone + Mul<Output = T>> MulAssign<T> for Vector2<T> {
    #[inline]
    fn mul_assign(&mut self, rhs: T) {
        *self = self.clone() * rhs
    }
}

impl<T: Clone + Div<Output = T>> Div<T> for Vector2<T> {
    type Output = Self;

    #[inline]
    fn div(self, rhs: T) -> Self {
        Self {
            x: self.x / rhs.clone(),
            y: self.y / rhs,
        }
    }
}

impl<T: Clone + Div<Output = T>> DivAssign<T> for Vector2<T> {
    #[inline]
    fn div_assign(&mut self, rhs: T) {
        *self = self.clone() / rhs
    }
}

impl<T: Clone + CheckedDiv<Output = T>> CheckedDiv<T> for Vector2<T> {
    type Output = Vector2<T>;

    #[inline]
    fn checked_div(self, rhs: T) -> Option<Vector2<T>> {
        Some(Self {
            x: self.x.checked_div(rhs.clone())?,
            y: self.y.checked_div(rhs)?,
        })
    }
}

impl<T: Neg<Output = T>> Neg for Vector2<T> {
    type Output = Vector2<T>;

    #[inline]
    fn neg(self) -> Vector2<T> {
        Vector2 {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl<T: Clone + Neg<Output = T>> NegAssign for Vector2<T> {
    #[inline]
    fn neg_assign(&mut self) {
        *self = -self.clone();
    }
}

impl<T: CheckedNeg<Output = T> + Clone> CheckedNeg for Vector2<T> {
    type Output = Vector2<T>;

    #[inline]
    fn checked_neg(self) -> Option<Vector2<T>> {
        Some(Vector2 {
            x: self.x.clone().checked_neg()?,
            y: self.y.checked_neg()?,
        })
    }
}

impl<T> From<[T; 2]> for Vector2<T> {
    #[inline]
    fn from(coords: [T; 2]) -> Self {
        let [x, y] = coords;

        Self { x, y }
    }
}

impl<T> From<Vector2<T>> for [T; 2] {
    #[inline]
    fn from(vector: Vector2<T>) -> Self {
        [vector.x, vector.y]
    }
}

impl<T: Clone> From<&[T; 2]> for Vector2<T> {
    #[inline]
    fn from(coords: &[T; 2]) -> Self {
        Self {
            x: coords[0].clone(),
            y: coords[1].clone(),
        }
    }
}

impl<T> From<(T, T)> for Vector2<T> {
    #[inline]
    fn from(coords: (T, T)) -> Self {
        Self {
            x: coords.0,
            y: coords.1,
        }
    }
}

impl<T: Clone> From<&(T, T)> for Vector2<T> {
    #[inline]
    fn from(coords: &(T, T)) -> Self {
        Self {
            x: coords.0.clone(),
            y: coords.1.clone(),
        }
    }
}

impl<T> From<Vector2<T>> for (T, T) {
    #[inline]
    fn from(vector: Vector2<T>) -> Self {
        (vector.x, vector.y)
    }
}

impl<T, U: CastFrom<T>> CastFrom<Vector2<T>> for Vector2<U> {
    #[inline]
    fn cast_from(vector: Vector2<T>) -> Self {
        Vector2 {
            x: U::cast_from(vector.x),
            y: U::cast_from(vector.y),
        }
    }
}

#[cfg(feature = "maplike")]
impl_maplike_traits_for_scalar!(T, Vector2);

#[cfg(feature = "undoredo")]
impl_undoredo_traits_for_scalar!(T, Vector2);

// TODO: the remaining traits.

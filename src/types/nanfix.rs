// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use core::cmp::Ordering;

use crate::{
    cmp::{NanfixEq, NanfixPartialEq, NanmaxOrd, NanmaxPartialOrd, NanminOrd, NanminPartialOrd},
    convert::CastFrom,
};

/// A wrapper to provide NaN-min total order to types with only partial order but with NaNs.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NanminOrdered<B>(pub B);

impl<B: NanfixPartialEq> PartialEq for NanminOrdered<B> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.nanfix_eq(other)
    }
}

impl<B: NanfixEq> Eq for NanminOrdered<B> {}

impl<B: NanminPartialOrd> PartialOrd for NanminOrdered<B> {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.nanmin_partial_cmp(&other.0)
    }
}

impl<B: NanminOrd> Ord for NanminOrdered<B> {
    #[inline(always)]
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.nanmin_cmp(&other.0)
    }
}

/// A wrapper to provide NaN-max total order to types with only partial order but with NaNs.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NanmaxOrdered<B>(pub B);

impl<B: NanfixPartialEq> PartialEq for NanmaxOrdered<B> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.nanfix_eq(other)
    }
}

impl<B: NanfixEq> Eq for NanmaxOrdered<B> {}

impl<B: NanmaxPartialOrd> PartialOrd for NanmaxOrdered<B> {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.nanmax_partial_cmp(&other.0)
    }
}

impl<B: NanmaxOrd> Ord for NanmaxOrdered<B> {
    #[inline(always)]
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.nanmax_cmp(&other.0)
    }
}

impl<T, B: CastFrom<T>> CastFrom<T> for NanminOrdered<B> {
    #[inline(always)]
    fn cast_from(value: T) -> Self {
        NanminOrdered(B::cast_from(value))
    }
}

impl<T, B: CastFrom<T>> CastFrom<T> for NanmaxOrdered<B> {
    #[inline(always)]
    fn cast_from(value: T) -> Self {
        NanmaxOrdered(B::cast_from(value))
    }
}

// Other trait impls are in `src/types/object.rs`.

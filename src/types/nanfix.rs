// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use core::cmp::Ordering;

use crate::cmp::{
    NanfixEq, NanfixPartialEq, NanmaxOrd, NanmaxPartialOrd, NanminOrd, NanminPartialOrd,
};

/// A wrapper to provide NaN-min total order to types with only partial order but with NaNs.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NanminOrdered<B>(pub B);

impl<B: NanfixPartialEq> PartialEq for NanminOrdered<B> {
    fn eq(&self, other: &Self) -> bool {
        self.nanfix_eq(other)
    }
}

impl<B: NanfixEq> Eq for NanminOrdered<B> {}

impl<B: NanminPartialOrd> PartialOrd for NanminOrdered<B> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.nanmin_partial_cmp(&other.0)
    }
}

impl<B: NanminOrd> Ord for NanminOrdered<B> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.nanmin_cmp(&other.0)
    }
}

/// A wrapper to provide NaN-max total order to types with only partial order but with NaNs.
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NanmaxOrdered<B>(pub B);

impl<B: NanfixPartialEq> PartialEq for NanmaxOrdered<B> {
    fn eq(&self, other: &Self) -> bool {
        self.nanfix_eq(other)
    }
}

impl<B: NanfixEq> Eq for NanmaxOrdered<B> {}

impl<B: NanmaxPartialOrd> PartialOrd for NanmaxOrdered<B> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.nanmax_partial_cmp(&other.0)
    }
}

impl<B: NanmaxOrd> Ord for NanmaxOrdered<B> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.nanmax_cmp(&other.0)
    }
}

// Trait impls are in `src/types/object.rs`.

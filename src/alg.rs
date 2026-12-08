// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Trait bundles for common algebraic structures.

use core::{fmt::Debug, ops::Add};

use crate::{
    cmp::NanfixOrd,
    elem::{One, Zero},
    fns::SignFns,
    ops::{AddGroupOps, FieldOps, RingOps},
};

/// Supertraits shared by all `*Kit` and `*Sensible` traits.
pub trait Sensible: Clone + Debug + Default + PartialEq {}
impl<T: Clone + Debug + Default + PartialEq> Sensible for T {}

/// Has total order, has field operations and identity elements, has common
/// sensible num traits.
///
/// Having field operations and identity elements alone doesn't imply being
/// a field -- it may as well be a meadow or skewfield, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait TofieldKit: Sensible + SignFns + TofieldOpsIds {}
impl<T: Sensible + SignFns + TofieldOpsIds> TofieldKit for T {}

/// Has NaN-fixed total order, has field operations and identity elements, has
/// common sensible num traits.
///
/// Having field operations and identity elements alone doesn't imply being
/// a field -- it may as well be a meadow or skewfield, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait NanfixTofieldKit: Sensible + SignFns + NanfixTofieldOpsIds {}
impl<T: Sensible + SignFns + NanfixTofieldOpsIds> NanfixTofieldKit for T {}

/// Has total order, has field operations and identity elements.
///
/// Having field operations and identity elements alone doesn't imply being
/// a field -- it may as well be a meadow or skewfield, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait TofieldOpsIds: Ord + FieldOpsIds {}
impl<T: Ord + FieldOpsIds> TofieldOpsIds for T {}

/// Has NaN-fixed total order, has field operations and identity elements.
///
/// Having field operations and identity elements alone doesn't imply being
/// a field -- it may as well be a meadow or skewfield, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait NanfixTofieldOpsIds: NanfixOrd + FieldOpsIds {}
impl<T: NanfixOrd + FieldOpsIds> NanfixTofieldOpsIds for T {}

/// Has partial order, has field operations and identity elements, has common
/// sensible num traits.
///
/// Having field operations and identity elements alone doesn't imply being
/// a field -- it may as well be a meadow or skewfield, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait PofieldKit: Sensible + PofieldOpsIds {}
impl<T: Sensible + PofieldOpsIds> PofieldKit for T {}

/// Has partial order, has field operations and identity elements.
///
/// Having field operations and identity elements alone doesn't imply being
/// a field -- it may as well be a meadow or skewfield, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait PofieldOpsIds: PartialOrd + FieldOpsIds {}
impl<T: PartialOrd + FieldOpsIds> PofieldOpsIds for T {}

/// Has field operations and identity elements, has common sensible num traits.
///
/// Having field operations and identity elements alone doesn't imply being
/// a field -- it may as well be a meadow or skewfield, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait FieldKit: Sensible + FieldOpsIds {}
impl<T: Sensible + TofieldOpsIds> FieldKit for T {}

/// Has field operations and identity elements.
///
/// Having field operations and identity elements alone doesn't imply being
/// a field -- it may as well be a meadow or skewfield, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait FieldOpsIds: Zero + One + FieldOps + Sized {}
impl<T: Zero + One + FieldOps + Sized> FieldOpsIds for T {}

/// Bundle trait of field operations and identity elements and common sensible
/// num traits.
pub trait FieldOpsSensible: Sensible + FieldOps {}
impl<T: Sensible + FieldOps> FieldOpsSensible for T {}

/// Has total order, has ring operations and identity elements, has common
/// sensible num traits.
///
/// Having ring operations and identity elements alone doesn't imply being a
/// ring -- it may as well be a near-ring, semiring, hemiring, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait ToringKit: Sensible + SignFns + ToringOpsIds {}
impl<T: Sensible + SignFns + ToringOpsIds> ToringKit for T {}

/// Has NaN-fixed total order, has ring operations and identity elements, has
/// common sensible num traits.
///
/// Having ring operations and identity elements alone doesn't imply being a
/// ring -- it may as well be a near-ring, semiring, hemiring, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait NanfixToringKit: Sensible + SignFns + NanfixToringOpsIds {}
impl<T: Sensible + SignFns + NanfixToringOpsIds> NanfixToringKit for T {}

/// Has total order, has ring operations and identity elements.
///
/// Having ring operations and identity elements alone doesn't imply being a
/// ring -- it may as well be a near-ring, semiring, hemiring, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait ToringOpsIds: Ord + RingOpsIds {}
impl<T: Ord + RingOpsIds> ToringOpsIds for T {}

/// Has NaN-fixed total order, has ring operations and identity elements.
///
/// Having ring operations and identity elements alone doesn't imply being a
/// ring -- it may as well be a near-ring, semiring, hemiring, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait NanfixToringOpsIds: NanfixOrd + RingOpsIds {}
impl<T: NanfixOrd + RingOpsIds> NanfixToringOpsIds for T {}

/// Has partial order, has ring operations and identity elements, has common
/// sensible num traits.
///
/// Having ring operations and identity elements alone doesn't imply being a
/// ring -- it may as well be a near-ring, semiring, hemiring, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait PoringKit: Sensible + PoringOpsIds {}
impl<T: Sensible + PoringOpsIds> PoringKit for T {}

/// Has partial order, has ring operations and identity elements.
///
/// Having ring operations and identity elements alone doesn't imply being a
/// ring -- it may as well be a near-ring, semiring, hemiring, or something else
/// entirely. This is why there's "Kit" in this trait's name.
pub trait PoringOpsIds: PartialOrd + RingOpsIds {}
impl<T: PartialOrd + RingOpsIds> PoringOpsIds for T {}

/// Has ring operations and identity elements, has common sensible num traits.
///
/// Having ring operations alone doesn't imply being a ring -- it may as well
/// be a near-ring, semiring, hemiring, or something else entirely. This is why
/// there's "Kit" in this trait's name.
pub trait RingKit: Sensible + RingOpsIds {}
impl<T: Sensible + RingOpsIds> RingKit for T {}

/// Has ring operations and identity elements.
///
/// Having ring operations and identity elements alone doesn't imply being a
/// ring -- it may as well be a near-ring, semiring, hemiring, or something else
/// entirely. This is why there's "OpsIds" in this trait's name.
pub trait RingOpsIds: Zero + One + RingOps + Sized {}
impl<T: Zero + One + RingOps + Sized> RingOpsIds for T {}

/// Bundle trait of ring operations and common sensible num traits.
pub trait RingOpsSensible: Sensible + RingOps {}
impl<T: Sensible + RingOps> RingOpsSensible for T {}

/// Has total order, has additive group operations and a zero element, has common
/// sensible num traits.
///
/// Having additive group operations alone doesn't imply being an (abelian) group
/// -- it may as well be a monoid, magma, or something else entirely. This is why
/// there's "Kit" in this trait's name.
pub trait AddTogroupKit: Sensible + SignFns + AddTogroupOpsIds {}
impl<T: Sensible + SignFns + AddTogroupOpsIds> AddTogroupKit for T {}

/// Has NaN-fixed total order, has additive group operations and a zero element,
/// has common sensible num traits.
///
/// Having additive group operations alone doesn't imply being an (abelian) group
/// -- it may as well be a monoid, magma, or something else entirely. This is why
/// there's "Kit" in this trait's name.
pub trait NanfixAddTogroupKit: Sensible + SignFns + NanfixAddTogroupOpsIds {}
impl<T: Sensible + SignFns + NanfixAddTogroupOpsIds> NanfixAddTogroupKit for T {}

/// Has total order, has additive group operations and a zero element.
///
/// Having additive group operations alone doesn't imply being an (abelian) group
/// -- it may as well be a monoid, magma, or something else entirely. This is why
/// there's "OpsIds" in this trait's name.
pub trait AddTogroupOpsIds: Ord + AddGroupOpsIds {}
impl<T: Ord + AddGroupOpsIds> AddTogroupOpsIds for T {}

/// Has NaN-fixed total order, has additive group operations and a zero element.
///
/// Having additive group operations alone doesn't imply being an (abelian) group
/// -- it may as well be a monoid, magma, or something else entirely. This is why
/// there's "OpsIds" in this trait's name.
pub trait NanfixAddTogroupOpsIds: NanfixOrd + AddGroupOpsIds {}
impl<T: NanfixOrd + AddGroupOpsIds> NanfixAddTogroupOpsIds for T {}

/// Has partial order, has additive group operations and a zero element, has common
/// sensible num traits.
///
/// Having additive group operations alone doesn't imply being an (abelian) group
/// -- it may as well be a monoid, magma, or something else entirely. This is why
/// there's "Kit" in this trait's name.
pub trait AddPogroupKit: Sensible + AddPogroupOpsIds {}
impl<T: Sensible + AddPogroupOpsIds> AddPogroupKit for T {}

/// Has partial order, has additive group operations and a zero element.
///
/// Having additive group operations alone doesn't imply being an (abelian) group
/// -- it may as well be a monoid, magma, or something else entirely. This is why
/// there's "OpsIds" in this trait's name.
pub trait AddPogroupOpsIds: PartialOrd + AddGroupOpsIds {}
impl<T: PartialOrd + AddGroupOpsIds> AddPogroupOpsIds for T {}

/// Has additive group operations and a zero element, has common sensible num traits.
///
/// Having additive group operations alone doesn't imply being an (abelian) group
/// -- it may as well be a monoid, magma, or something else entirely. This is why
/// there's "Kit" in this trait's name.
pub trait AddGroupKit: Sensible + AddGroupOpsIds {}
impl<T: Sensible + AddGroupOpsIds> AddGroupKit for T {}

/// Has additive group operations and a zero element.
///
/// Having additive group operations alone doesn't imply being an (abelian) group
/// -- it may as well be a monoid, magma, or something else entirely. This is why
/// there's "OpsIds" in this trait's name.
pub trait AddGroupOpsIds: Zero + AddGroupOps + Sized {}
impl<T: Zero + AddGroupOps + Sized> AddGroupOpsIds for T {}

/// Bundle trait of additive group operations and common sensible num traits.
pub trait AddGroupOpsSensible: Sensible + AddGroupOps {}
impl<T: Sensible + AddGroupOps> AddGroupOpsSensible for T {}

/// Has addition and common sensible num traits.
pub trait AddMagmaKit: Sensible + Add<Output = Self> + Sized {}
impl<T: Sensible + Add<Output = Self> + Sized> AddMagmaKit for T {}

/// Has total order and addition, has common sensible num traits.
pub trait AddTomagmaKit: Sensible + Ord + Add<Output = Self> + Sized {}
impl<T: Sensible + Ord + Add<Output = Self> + Sized> AddTomagmaKit for T {}

/// Has NaN-fixed total order and addition, has common sensible num traits.
pub trait NanfixAddTomagmaKit: Sensible + NanfixOrd + Add<Output = Self> + Sized {}
impl<T: Sensible + NanfixOrd + Add<Output = Self> + Sized> NanfixAddTomagmaKit for T {}

/// Has partial order and addition, has common sensible num traits.
pub trait AddPomagmaKit: Sensible + PartialOrd + Add<Output = Self> + Sized {}
impl<T: Sensible + PartialOrd + Add<Output = Self> + Sized> AddPomagmaKit for T {}

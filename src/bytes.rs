// SPDX-FileCopyrightText: 2026 numlike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Byte array conversions for numeric values.

use core::mem::size_of;
use core::num::{Saturating, Wrapping};

use crate::types::{NanmaxOrdered, NanminOrdered, Object};

/// Returns the memory representation of this value as a byte array in
/// big-endian (network) byte order.
pub trait ToBeBytes {
    /// The resulting type after applying the operation.
    type Output;

    /// Returns the memory representation of this number as a byte array in
    /// big-endian (network) byte order.
    fn to_be_bytes(self) -> Self::Output;
}

impl_simple_trait_as_trait!(ToBeBytes; [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = <B as ToBeBytes>::Output;

    #[inline(always)]
    fn to_be_bytes(self) -> Self::Output {
        <B as ToBeBytes>::to_be_bytes(self.0)
    }

});

impl_simple_trait_as_inherent!(ToBeBytes; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns the memory representation of this number as a byte array in
    /// big-endian (network) byte order.
    #[inline(always)]
    pub fn to_be_bytes(self) -> <B as ToBeBytes>::Output {
        <B as ToBeBytes>::to_be_bytes(self.0)
    }

});

/// Returns the memory representation of this value as a byte array in
/// little-endian byte order.
pub trait ToLeBytes {
    /// The resulting type after applying the operation.
    type Output;

    /// Returns the memory representation of this number as a byte array in
    /// little-endian byte order.
    fn to_le_bytes(self) -> Self::Output;
}

impl_simple_trait_as_trait!(ToLeBytes; [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = <B as ToLeBytes>::Output;

    #[inline(always)]
    fn to_le_bytes(self) -> Self::Output {
        <B as ToLeBytes>::to_le_bytes(self.0)
    }

});

impl_simple_trait_as_inherent!(ToLeBytes; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns the memory representation of this number as a byte array in
    /// little-endian byte order.
    #[inline(always)]
    pub fn to_le_bytes(self) -> <B as ToLeBytes>::Output {
        <B as ToLeBytes>::to_le_bytes(self.0)
    }

});

/// Returns the memory representation of this value as a byte array in native
/// byte order.
///
/// As the target platform’s native endianness is used, portable code should use
/// [`to_be_bytes`] or [`to_le_bytes`], as appropriate, instead.
pub trait ToNeBytes {
    /// The resulting type after applying the operation.
    type Output;

    /// Returns the memory representation of this number as a byte array in
    /// native byte order.
    fn to_ne_bytes(self) -> Self::Output;
}

impl_simple_trait_as_trait!(ToNeBytes; [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = <B as ToNeBytes>::Output;

    #[inline(always)]
    fn to_ne_bytes(self) -> Self::Output {
        <B as ToNeBytes>::to_ne_bytes(self.0)
    }

});

impl_simple_trait_as_inherent!(ToNeBytes; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Returns the memory representation of this number as a byte array in
    /// native byte order.
    #[inline(always)]
    pub fn to_ne_bytes(self) -> <B as ToNeBytes>::Output {
        <B as ToNeBytes>::to_ne_bytes(self.0)
    }

});

/// Creates a value from its representation as a byte array in big-endian byte
/// order.
pub trait FromBeBytes {
    /// The resulting type after applying the operation.
    type Output;

    /// Creates a value from its representation as a byte array in big-endian
    /// byte order.
    fn from_be_bytes(bytes: Self::Output) -> Self;
}

impl_simple_trait_as_trait!(FromBeBytes; [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = <B as FromBeBytes>::Output;

    #[inline(always)]
    fn from_be_bytes(bytes: Self::Output) -> Self {
        Self(<B as FromBeBytes>::from_be_bytes(bytes))
    }

});

impl_simple_trait_as_inherent!(FromBeBytes; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Creates a value from its representation as a byte array in big-endian
    /// byte order.
    #[inline(always)]
    pub fn from_be_bytes(bytes: <B as FromBeBytes>::Output) -> Self {
        Self(<B as FromBeBytes>::from_be_bytes(bytes))
    }

});

/// Creates a value from its representation as a byte array in little-endian
/// byte order.
pub trait FromLeBytes {
    /// The resulting type after applying the operation.
    type Output;

    /// Creates a value from its representation as a byte array in little-endian
    /// byte order.
    fn from_le_bytes(bytes: Self::Output) -> Self;
}

impl_simple_trait_as_trait!(FromLeBytes; [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = <B as FromLeBytes>::Output;

    #[inline(always)]
    fn from_le_bytes(bytes: Self::Output) -> Self {
        Self(<B as FromLeBytes>::from_le_bytes(bytes))
    }

});

impl_simple_trait_as_inherent!(FromLeBytes; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Creates a value from its representation as a byte array in little-endian
    /// byte order.
    #[inline(always)]
    pub fn from_le_bytes(bytes: <B as FromLeBytes>::Output) -> Self {
        Self(<B as FromLeBytes>::from_le_bytes(bytes))
    }

});

/// Creates a value from its representation as a byte array in native byte
/// order.
///
/// As the target platform’s native endianness is used, portable code should use
/// [`from_be_bytes`] or [`from_le_bytes`], as appropriate, instead.
pub trait FromNeBytes {
    /// The resulting type after applying the operation.
    type Output;

    /// Creates a value from its representation as a byte array in native byte
    /// order.
    ///
    /// As the target platform’s native endianness is used, portable code should
    /// use [`from_be_bytes`] or [`from_le_bytes`], as appropriate, instead.
    fn from_ne_bytes(bytes: Self::Output) -> Self;
}

impl_simple_trait_as_trait!(FromNeBytes; [Object, NanminOrdered, NanmaxOrdered]; {
    type Output = <B as FromNeBytes>::Output;

    #[inline(always)]
    fn from_ne_bytes(bytes: Self::Output) -> Self {
        Self(<B as FromNeBytes>::from_ne_bytes(bytes))
    }

});

impl_simple_trait_as_inherent!(FromNeBytes; [Object, NanminOrdered, NanmaxOrdered]; {
    /// Creates a value from its representation as a byte array in native byte
    /// order.
    ///
    /// As the target platform’s native endianness is used, portable code should
    /// use [`from_be_bytes`] or [`from_le_bytes`], as appropriate, instead.
    #[inline(always)]
    pub fn from_ne_bytes(bytes: <B as FromNeBytes>::Output) -> Self {
        Self(<B as FromNeBytes>::from_ne_bytes(bytes))
    }

});

macro_rules! impl_bytes_traits {
    ($ty:ty) => {
        impl ToBeBytes for $ty {
            type Output = [u8; size_of::<$ty>()];

            #[inline]
            fn to_be_bytes(self) -> Self::Output {
                <$ty>::to_be_bytes(self)
            }
        }

        impl ToLeBytes for $ty {
            type Output = [u8; size_of::<$ty>()];

            #[inline]
            fn to_le_bytes(self) -> Self::Output {
                <$ty>::to_le_bytes(self)
            }
        }

        impl ToNeBytes for $ty {
            type Output = [u8; size_of::<$ty>()];

            #[inline]
            fn to_ne_bytes(self) -> Self::Output {
                <$ty>::to_ne_bytes(self)
            }
        }

        impl FromBeBytes for $ty {
            type Output = [u8; size_of::<$ty>()];

            #[inline]
            fn from_be_bytes(bytes: Self::Output) -> Self {
                <$ty>::from_be_bytes(bytes)
            }
        }

        impl FromLeBytes for $ty {
            type Output = [u8; size_of::<$ty>()];

            #[inline]
            fn from_le_bytes(bytes: Self::Output) -> Self {
                <$ty>::from_le_bytes(bytes)
            }
        }

        impl FromNeBytes for $ty {
            type Output = [u8; size_of::<$ty>()];

            #[inline]
            fn from_ne_bytes(bytes: Self::Output) -> Self {
                <$ty>::from_ne_bytes(bytes)
            }
        }
    };
    ($ty:ty, $nonnegative_tests_mod:ident) => {
        impl_bytes_traits!($ty);

        test_bytes_traits_nonnegative!($ty, $nonnegative_tests_mod);
    };
    ($ty:ty, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
        impl_bytes_traits!($ty, $nonnegative_tests_mod);

        test_bytes_traits_negative!($ty, $negative_tests_mod);
    };
}

macro_rules! impl_bytes_traits_via_inner {
    ($ty:ty, $inner:ty) => {
        impl ToBeBytes for $ty {
            type Output = [u8; size_of::<$ty>()];

            #[inline]
            fn to_be_bytes(self) -> Self::Output {
                self.0.to_be_bytes()
            }
        }

        impl ToLeBytes for $ty {
            type Output = [u8; size_of::<$ty>()];

            #[inline]
            fn to_le_bytes(self) -> Self::Output {
                self.0.to_le_bytes()
            }
        }

        impl ToNeBytes for $ty {
            type Output = [u8; size_of::<$ty>()];

            #[inline]
            fn to_ne_bytes(self) -> Self::Output {
                self.0.to_ne_bytes()
            }
        }

        impl FromBeBytes for $ty {
            type Output = [u8; size_of::<$ty>()];

            #[inline]
            fn from_be_bytes(bytes: Self::Output) -> Self {
                Self(<$inner>::from_be_bytes(bytes))
            }
        }

        impl FromLeBytes for $ty {
            type Output = [u8; size_of::<$ty>()];

            #[inline]
            fn from_le_bytes(bytes: Self::Output) -> Self {
                Self(<$inner>::from_le_bytes(bytes))
            }
        }

        impl FromNeBytes for $ty {
            type Output = [u8; size_of::<$ty>()];

            #[inline]
            fn from_ne_bytes(bytes: Self::Output) -> Self {
                Self(<$inner>::from_ne_bytes(bytes))
            }
        }
    };
    ($ty:ty, $inner:ty, $nonnegative_tests_mod:ident) => {
        impl_bytes_traits_via_inner!($ty, $inner);

        test_bytes_traits_nonnegative!($ty, $nonnegative_tests_mod);
    };
    ($ty:ty, $inner:ty, $nonnegative_tests_mod:ident, $negative_tests_mod:ident) => {
        impl_bytes_traits_via_inner!($ty, $inner, $nonnegative_tests_mod);

        test_bytes_traits_negative!($ty, $negative_tests_mod);
    };
}

macro_rules! test_bytes_traits_nonnegative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::bytes::*;
            use crate::elem::*;
            use crate::types::Object;

            #[test]
            fn test_roundtrip() {
                let zero = <$ty as AssocConstZero>::ZERO;
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert_eq!(
                    <$ty as FromBeBytes>::from_be_bytes(<$ty as ToBeBytes>::to_be_bytes(zero)),
                    zero
                );
                assert_eq!(
                    <$ty as FromBeBytes>::from_be_bytes(<$ty as ToBeBytes>::to_be_bytes(one)),
                    one
                );
                assert_eq!(
                    <$ty as FromBeBytes>::from_be_bytes(<$ty as ToBeBytes>::to_be_bytes(two)),
                    two
                );
                assert_eq!(
                    <$ty as FromBeBytes>::from_be_bytes(<$ty as ToBeBytes>::to_be_bytes(four)),
                    four
                );

                assert_eq!(
                    <$ty as FromLeBytes>::from_le_bytes(<$ty as ToLeBytes>::to_le_bytes(zero)),
                    zero
                );
                assert_eq!(
                    <$ty as FromLeBytes>::from_le_bytes(<$ty as ToLeBytes>::to_le_bytes(one)),
                    one
                );
                assert_eq!(
                    <$ty as FromLeBytes>::from_le_bytes(<$ty as ToLeBytes>::to_le_bytes(two)),
                    two
                );
                assert_eq!(
                    <$ty as FromLeBytes>::from_le_bytes(<$ty as ToLeBytes>::to_le_bytes(four)),
                    four
                );

                assert_eq!(
                    <$ty as FromNeBytes>::from_ne_bytes(<$ty as ToNeBytes>::to_ne_bytes(zero)),
                    zero
                );
                assert_eq!(
                    <$ty as FromNeBytes>::from_ne_bytes(<$ty as ToNeBytes>::to_ne_bytes(one)),
                    one
                );
                assert_eq!(
                    <$ty as FromNeBytes>::from_ne_bytes(<$ty as ToNeBytes>::to_ne_bytes(two)),
                    two
                );
                assert_eq!(
                    <$ty as FromNeBytes>::from_ne_bytes(<$ty as ToNeBytes>::to_ne_bytes(four)),
                    four
                );

                assert_eq!(Object::new(two).to_be_bytes(), ToBeBytes::to_be_bytes(two));
                assert_eq!(Object::new(two).to_le_bytes(), ToLeBytes::to_le_bytes(two));
                assert_eq!(Object::new(two).to_ne_bytes(), ToNeBytes::to_ne_bytes(two));
                assert_eq!(
                    Object::<$ty>::from_be_bytes(ToBeBytes::to_be_bytes(two)),
                    Object::new(FromBeBytes::from_be_bytes(ToBeBytes::to_be_bytes(two)))
                );
                assert_eq!(
                    Object::<$ty>::from_le_bytes(ToLeBytes::to_le_bytes(two)),
                    Object::new(FromLeBytes::from_le_bytes(ToLeBytes::to_le_bytes(two)))
                );
                assert_eq!(
                    Object::<$ty>::from_ne_bytes(ToNeBytes::to_ne_bytes(two)),
                    Object::new(FromNeBytes::from_ne_bytes(ToNeBytes::to_ne_bytes(two)))
                );
            }

            #[test]
            fn test_be_to_le() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                let mut be_one = <$ty as ToBeBytes>::to_be_bytes(one);
                let mut be_two = <$ty as ToBeBytes>::to_be_bytes(two);
                let mut be_four = <$ty as ToBeBytes>::to_be_bytes(four);

                be_one.reverse();
                be_two.reverse();
                be_four.reverse();

                assert_eq!(be_one, <$ty as ToLeBytes>::to_le_bytes(one));
                assert_eq!(be_two, <$ty as ToLeBytes>::to_le_bytes(two));
                assert_eq!(be_four, <$ty as ToLeBytes>::to_le_bytes(four));
            }
        }
    };
}

macro_rules! test_bytes_traits_negative {
    ($ty:ty, $tests_mod:ident) => {
        #[cfg(test)]
        mod $tests_mod {
            use crate::bytes::*;
            use crate::elem::*;
            use crate::types::Object;

            #[test]
            fn test_roundtrip() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                assert_eq!(
                    <$ty as FromBeBytes>::from_be_bytes(<$ty as ToBeBytes>::to_be_bytes(-one)),
                    -one
                );
                assert_eq!(
                    <$ty as FromBeBytes>::from_be_bytes(<$ty as ToBeBytes>::to_be_bytes(-two)),
                    -two
                );
                assert_eq!(
                    <$ty as FromBeBytes>::from_be_bytes(<$ty as ToBeBytes>::to_be_bytes(-four)),
                    -four
                );

                assert_eq!(
                    <$ty as FromLeBytes>::from_le_bytes(<$ty as ToLeBytes>::to_le_bytes(-one)),
                    -one
                );
                assert_eq!(
                    <$ty as FromLeBytes>::from_le_bytes(<$ty as ToLeBytes>::to_le_bytes(-two)),
                    -two
                );
                assert_eq!(
                    <$ty as FromLeBytes>::from_le_bytes(<$ty as ToLeBytes>::to_le_bytes(-four)),
                    -four
                );

                assert_eq!(
                    <$ty as FromNeBytes>::from_ne_bytes(<$ty as ToNeBytes>::to_ne_bytes(-one)),
                    -one
                );
                assert_eq!(
                    <$ty as FromNeBytes>::from_ne_bytes(<$ty as ToNeBytes>::to_ne_bytes(-two)),
                    -two
                );
                assert_eq!(
                    <$ty as FromNeBytes>::from_ne_bytes(<$ty as ToNeBytes>::to_ne_bytes(-four)),
                    -four
                );

                assert_eq!(
                    Object::new(-two).to_be_bytes(),
                    ToBeBytes::to_be_bytes(-two)
                );
                assert_eq!(
                    Object::new(-two).to_le_bytes(),
                    ToLeBytes::to_le_bytes(-two)
                );
                assert_eq!(
                    Object::new(-two).to_ne_bytes(),
                    ToNeBytes::to_ne_bytes(-two)
                );
                assert_eq!(
                    Object::<$ty>::from_be_bytes(ToBeBytes::to_be_bytes(-two)),
                    Object::new(FromBeBytes::from_be_bytes(ToBeBytes::to_be_bytes(-two)))
                );
                assert_eq!(
                    Object::<$ty>::from_le_bytes(ToLeBytes::to_le_bytes(-two)),
                    Object::new(FromLeBytes::from_le_bytes(ToLeBytes::to_le_bytes(-two)))
                );
                assert_eq!(
                    Object::<$ty>::from_ne_bytes(ToNeBytes::to_ne_bytes(-two)),
                    Object::new(FromNeBytes::from_ne_bytes(ToNeBytes::to_ne_bytes(-two)))
                );
            }

            #[test]
            fn test_be_to_le() {
                let one = <$ty as AssocConstOne>::ONE;
                let two = one + one;
                let four = two + two;

                let mut be_one = <$ty as ToBeBytes>::to_be_bytes(-one);
                let mut be_two = <$ty as ToBeBytes>::to_be_bytes(-two);
                let mut be_four = <$ty as ToBeBytes>::to_be_bytes(-four);

                be_one.reverse();
                be_two.reverse();
                be_four.reverse();

                assert_eq!(be_one, <$ty as ToLeBytes>::to_le_bytes(-one));
                assert_eq!(be_two, <$ty as ToLeBytes>::to_le_bytes(-two));
                assert_eq!(be_four, <$ty as ToLeBytes>::to_le_bytes(-four));
            }
        }
    };
}

for_signed_ints!(impl_bytes_traits);

for_unsigned_ints!(impl_bytes_traits);

impl_bytes_traits!(f32, f32_nonnegative_tests, f32_negative_tests);
impl_bytes_traits!(f64, f64_nonnegative_tests, f64_negative_tests);

impl_bytes_traits_via_inner!(
    Wrapping<i8>,
    i8,
    wrapping_i8_nonnegative_tests,
    wrapping_i8_negative_tests
);
impl_bytes_traits_via_inner!(
    Wrapping<i16>,
    i16,
    wrapping_i16_nonnegative_tests,
    wrapping_i16_negative_tests
);
impl_bytes_traits_via_inner!(
    Wrapping<i32>,
    i32,
    wrapping_i32_nonnegative_tests,
    wrapping_i32_negative_tests
);
impl_bytes_traits_via_inner!(
    Wrapping<i64>,
    i64,
    wrapping_i64_nonnegative_tests,
    wrapping_i64_negative_tests
);
impl_bytes_traits_via_inner!(
    Wrapping<i128>,
    i128,
    wrapping_i128_nonnegative_tests,
    wrapping_i128_negative_tests
);
impl_bytes_traits_via_inner!(
    Wrapping<isize>,
    isize,
    wrapping_isize_nonnegative_tests,
    wrapping_isize_negative_tests
);

impl_bytes_traits_via_inner!(Wrapping<u8>, u8, wrapping_u8_tests);
impl_bytes_traits_via_inner!(Wrapping<u16>, u16, wrapping_u16_tests);
impl_bytes_traits_via_inner!(Wrapping<u32>, u32, wrapping_u32_tests);
impl_bytes_traits_via_inner!(Wrapping<u64>, u64, wrapping_u64_tests);
impl_bytes_traits_via_inner!(Wrapping<u128>, u128, wrapping_u128_tests);
impl_bytes_traits_via_inner!(Wrapping<usize>, usize, wrapping_usize_tests);

impl_bytes_traits_via_inner!(
    Saturating<i8>,
    i8,
    saturating_i8_nonnegative_tests,
    saturating_i8_negative_tests
);
impl_bytes_traits_via_inner!(
    Saturating<i16>,
    i16,
    saturating_i16_nonnegative_tests,
    saturating_i16_negative_tests
);
impl_bytes_traits_via_inner!(
    Saturating<i32>,
    i32,
    saturating_i32_nonnegative_tests,
    saturating_i32_negative_tests
);
impl_bytes_traits_via_inner!(
    Saturating<i64>,
    i64,
    saturating_i64_nonnegative_tests,
    saturating_i64_negative_tests
);
impl_bytes_traits_via_inner!(
    Saturating<i128>,
    i128,
    saturating_i128_nonnegative_tests,
    saturating_i128_negative_tests
);
impl_bytes_traits_via_inner!(
    Saturating<isize>,
    isize,
    saturating_isize_nonnegative_tests,
    saturating_isize_negative_tests
);

impl_bytes_traits_via_inner!(Saturating<u8>, u8, saturating_u8_tests);
impl_bytes_traits_via_inner!(Saturating<u16>, u16, saturating_u16_tests);
impl_bytes_traits_via_inner!(Saturating<u32>, u32, saturating_u32_tests);
impl_bytes_traits_via_inner!(Saturating<u64>, u64, saturating_u64_tests);
impl_bytes_traits_via_inner!(Saturating<u128>, u128, saturating_u128_tests);
impl_bytes_traits_via_inner!(Saturating<usize>, usize, saturating_usize_tests);

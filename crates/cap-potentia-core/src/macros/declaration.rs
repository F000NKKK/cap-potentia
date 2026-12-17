/// Declares a domain-specific capability set with explicit, stable bit masks.
/// Apply type-level `cfg` to the macro invocation, not inside it.
///
/// ```compile_fail
/// cap_potentia_core::capabilities! { Bad: u8 { A = 1, B = 1 } }
/// ```
/// ```compile_fail
/// cap_potentia_core::capabilities! { Bad: u8 { A = 3 } }
/// ```
/// ```compile_fail
/// cap_potentia_core::capabilities! { Bad: u8 { A = 0 } }
/// ```
///
/// Unknown bits are rejected by `from_bits`. Masks must be distinct single bits.
///
/// ```
/// use cap_potentia_core::{capabilities, CapabilitySet};
/// capabilities! {
///     pub Network: u32 {
///         READ = 1,
///         WRITE = 2,
///     }
/// }
/// assert!(Network::READ.union(Network::WRITE).contains(Network::READ));
/// assert_eq!(Network::READ.require(Network::WRITE).unwrap_err().missing(), Network::WRITE);
/// ```
#[macro_export]
macro_rules! capabilities {
    ($(#[doc = $doc:literal])* $vis:vis $name:ident : $bits:ty { $($flags:tt)* }) => {
        $crate::__potentia_set!($(#[doc = $doc])* $vis $name : $bits { $($flags)* });
        impl $crate::NativeSet for $name {}
    };
}

/// Declares a separate set of opt-in additions.
///
/// ```compile_fail
/// use cap_potentia_core::{additions, CapabilityProvider};
/// additions! { pub Extra: u32 { FALLBACK = 1 } }
/// struct Provider;
/// impl CapabilityProvider for Provider {
///     type Set = Extra;
///     fn capabilities(&self) -> Extra { Extra::FALLBACK }
/// }
/// ```
#[macro_export]
macro_rules! additions {
    ($(#[doc = $doc:literal])* $vis:vis $name:ident : $bits:ty { $($flags:tt)* }) => {
        $crate::__potentia_set!($(#[doc = $doc])* $vis $name : $bits { $($flags)* });
        impl $crate::AdditionSet for $name {}
    };
}

/// Shared implementation of the declaration macros.
#[doc(hidden)]
#[macro_export]
macro_rules! __potentia_set {
    ($(#[doc = $type_doc:literal])* $vis:vis $name:ident : $bits:ty {
        $($(#[cfg($condition:meta)])* $(#[doc = $doc:literal])* $flag:ident = $value:expr),* $(,)?
    }) => {
        $(#[doc = $type_doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
        #[repr(transparent)]
        $vis struct $name($bits);

        impl $name {
            $($(#[cfg($condition)])* $(#[doc = $doc])* pub const $flag: Self = Self($value);)*
            /// All declared flags.
            pub const ALL: Self = {
                #[allow(unused_mut)]
                let mut bits: $bits = 0;
                $(
                    $(#[cfg($condition)])*
                    { bits |= $value; }
                )*
                Self(bits)
            };
            /// Checks whether no flags are set.
            #[inline]
            pub const fn is_empty(self) -> bool { self.0 == 0 }
            /// Checks whether every requested flag is present.
            #[inline]
            pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
            /// Checks whether any flag is shared.
            #[inline]
            pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
            /// Combines two sets.
            #[inline]
            pub const fn union(self, other: Self) -> Self { Self(self.0 | other.0) }
            /// Returns shared flags.
            #[inline]
            pub const fn intersection(self, other: Self) -> Self { Self(self.0 & other.0) }
            /// Removes flags.
            #[inline]
            pub const fn difference(self, other: Self) -> Self { Self(self.0 & !other.0) }
            /// Counts enabled flags.
            #[inline]
            pub const fn count(self) -> u32 { self.0.count_ones() }
            /// Returns an empty set.
            #[inline]
            pub const fn empty() -> Self { Self(0) }
            /// Returns the underlying mask.
            #[inline]
            pub const fn bits(self) -> $bits { self.0 }
            /// Rejects masks containing unknown flags.
            #[inline]
            pub const fn from_bits(bits: $bits) -> Option<Self> {
                if bits & !Self::ALL.0 == 0 { Some(Self(bits)) } else { None }
            }
        }

        const _: () = {
            #[allow(unused_mut)]
            let mut seen: $bits = 0;
            $(
                $(#[cfg($condition)])*
                {
                    assert!($name::$flag.0.count_ones() == 1);
                    assert!(seen & $name::$flag.0 == 0);
                    seen |= $name::$flag.0;
                }
            )*
            let _ = seen;
        };

        impl $crate::DescribedSet for $name {
            const FLAGS: &'static [$crate::Flag<Self>] = &[
                $(
                    $(#[cfg($condition)])*
                    $crate::Flag { name: stringify!($flag), value: Self::$flag },
                )*
            ];
        }

        impl core::ops::BitOrAssign for $name {
            #[inline]
            fn bitor_assign(&mut self, rhs: Self) { *self = self.union(rhs); }
        }
        impl core::ops::BitAndAssign for $name {
            #[inline]
            fn bitand_assign(&mut self, rhs: Self) { *self = self.intersection(rhs); }
        }
        impl core::ops::SubAssign for $name {
            #[inline]
            fn sub_assign(&mut self, rhs: Self) { *self = self.difference(rhs); }
        }
        impl core::iter::FromIterator<Self> for $name {
            #[inline]
            fn from_iter<I: IntoIterator<Item = Self>>(iter: I) -> Self {
                iter.into_iter().fold(Self::empty(), Self::union)
            }
        }
        impl core::ops::BitOr for $name {
            type Output = Self;
            #[inline]
            fn bitor(self, rhs: Self) -> Self { self.union(rhs) }
        }
        impl core::ops::BitAnd for $name {
            type Output = Self;
            #[inline]
            fn bitand(self, rhs: Self) -> Self { self.intersection(rhs) }
        }
        impl core::ops::Sub for $name {
            type Output = Self;
            #[inline]
            fn sub(self, rhs: Self) -> Self { self.difference(rhs) }
        }
        impl core::ops::Not for $name {
            type Output = Self;
            #[inline]
            fn not(self) -> Self { Self::ALL.difference(self) }
        }
        impl $crate::CapabilitySet for $name {
            #[inline]
            fn contains(self, requested: Self) -> bool { self.contains(requested) }
            #[inline]
            fn empty() -> Self { Self::empty() }
            #[inline]
            fn intersection(self, other: Self) -> Self { Self(self.0 & other.0) }
            #[inline]
            fn union(self, other: Self) -> Self { Self(self.0 | other.0) }
            #[inline]
            fn difference(self, other: Self) -> Self { Self(self.0 & !other.0) }
        }
    };
}

/// Constructs a typed set in a const context, including an empty set.
#[macro_export]
macro_rules! capability_set {
    ($domain:ty; $($flag:ident),* $(,)?) => {
        <$domain>::empty() $(.union(<$domain>::$flag))*
    };
}

#![no_std]
#![forbid(unsafe_code)]
//! Portable, domain-typed capability requirements.

/// A set of capabilities belonging to one domain.
pub trait CapabilitySet: Copy + Eq {
    /// Returns an empty set.
    fn empty() -> Self;
    /// Returns the intersection of two sets.
    fn intersection(self, other: Self) -> Self;
    /// Returns the union of two sets.
    fn union(self, other: Self) -> Self;
    /// Removes the flags in another set.
    fn difference(self, other: Self) -> Self;
    /// Checks whether every requested flag is present.
    fn contains(self, requested: Self) -> bool {
        self.intersection(requested) == requested
    }
    /// Requires every requested flag.
    fn require(self, requested: Self) -> Result<(), Unsupported<Self>> {
        if self.contains(requested) {
            Ok(())
        } else {
            Err(Unsupported {
                requested,
                available: self,
            })
        }
    }
}

/// Marker for native capability sets.
pub trait NativeSet: CapabilitySet {}

/// Marker for explicitly opted-in alternative guarantees.
pub trait AdditionSet: CapabilitySet {}

/// Reports optional additions independently of native capabilities.
pub trait AdditionProvider {
    /// Domain-specific addition set.
    type Set: AdditionSet;
    /// Available additions; availability does not activate them.
    fn additions(&self) -> Self::Set {
        Self::Set::empty()
    }
    /// Checks an explicit addition requirement.
    fn require_additions(&self, requested: Self::Set) -> Result<(), Unsupported<Self::Set>> {
        self.additions().require(requested)
    }
}

/// A failed capability requirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unsupported<S> {
    requested: S,
    available: S,
}

impl<S: CapabilitySet> Unsupported<S> {
    /// The original requirement.
    pub fn requested(self) -> S {
        self.requested
    }
    /// The observed available set.
    pub fn available(self) -> S {
        self.available
    }
    /// The missing subset.
    pub fn missing(self) -> S {
        self.requested.difference(self.available)
    }
}

impl<S: CapabilitySet + core::fmt::Debug> core::fmt::Display for Unsupported<S> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "unsupported capabilities: {:?}", self.missing())
    }
}

impl<S: CapabilitySet + core::fmt::Debug> core::error::Error for Unsupported<S> {}

/// Reports native capabilities, without implying authorization.
pub trait CapabilityProvider {
    /// Domain-specific capability set.
    type Set: NativeSet;
    /// Currently available native capabilities.
    fn capabilities(&self) -> Self::Set;
    /// Checks a requirement against one observed snapshot.
    fn require(&self, requested: Self::Set) -> Result<(), Unsupported<Self::Set>> {
        self.capabilities().require(requested)
    }
    /// Checks whether all requested capabilities are available.
    fn supports(&self, requested: Self::Set) -> bool {
        self.capabilities().contains(requested)
    }
}

/// Declares a domain-specific capability set with explicit, stable bit masks.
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
    ($(#[$meta:meta])* $vis:vis $name:ident : $bits:ty { $($flags:tt)* }) => {
        $crate::__potentia_set!($(#[$meta])* $vis $name : $bits { $($flags)* });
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
    ($(#[$meta:meta])* $vis:vis $name:ident : $bits:ty { $($flags:tt)* }) => {
        $crate::__potentia_set!($(#[$meta])* $vis $name : $bits { $($flags)* });
        impl $crate::AdditionSet for $name {}
    };
}

/// Shared implementation of the declaration macros.
#[doc(hidden)]
#[macro_export]
macro_rules! __potentia_set {
    ($(#[$meta:meta])* $vis:vis $name:ident : $bits:ty {
        $($(#[$flag_meta:meta])* $flag:ident = $value:expr),* $(,)?
    }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
        #[repr(transparent)]
        $vis struct $name($bits);

        impl $name {
            $($(#[$flag_meta])* pub const $flag: Self = Self($value);)*
            /// All declared flags.
            pub const ALL: Self = Self(0 $(| $value)*);
            /// Returns an empty set.
            pub const fn empty() -> Self { Self(0) }
            /// Returns the underlying mask.
            pub const fn bits(self) -> $bits { self.0 }
            /// Rejects masks containing unknown flags.
            pub const fn from_bits(bits: $bits) -> Option<Self> {
                if bits & !Self::ALL.0 == 0 { Some(Self(bits)) } else { None }
            }
        }

        const _: () = {
            let mut seen: $bits = 0;
            $(
                assert!($name::$flag.0.count_ones() == 1);
                assert!(seen & $name::$flag.0 == 0);
                seen |= $name::$flag.0;
            )*
            let _ = seen;
        };

        impl $crate::CapabilitySet for $name {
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

#[cfg(test)]
mod tests {
    use super::*;

    capabilities! {
        Test: u32 {
            READ = 1,
            WRITE = 2,
            WATCH = 4,
        }
    }

    #[test]
    fn exhaustive_set_operations() {
        for a in 0..8 {
            for b in 0..8 {
                let left = Test::from_bits(a).unwrap();
                let right = Test::from_bits(b).unwrap();
                assert_eq!(left.union(right).bits(), a | b);
                assert_eq!(left.intersection(right).bits(), a & b);
                assert_eq!(left.difference(right).bits(), a & !b);
                assert_eq!(left.contains(right), a & b == b);
                match left.require(right) {
                    Ok(()) => assert_eq!(a & b, b),
                    Err(error) => {
                        assert_eq!(error.requested(), right);
                        assert_eq!(error.available(), left);
                        assert_eq!(error.missing().bits(), b & !a);
                    }
                }
            }
        }
        assert_eq!(Test::empty().bits(), 0);
        assert_eq!(Test::ALL.bits(), 7);
        assert_eq!(Test::from_bits(8), None);
        assert_eq!(Test::READ.bits(), 1);
        assert_eq!(Test::WRITE.bits(), 2);
        assert_eq!(Test::WATCH.bits(), 4);
    }
}

#[cfg(test)]
mod addition_tests {
    use super::*;

    additions! {
        Extra: u32 {
            EVENTUAL_MONITORING = 1,
        }
    }

    struct Provider;

    impl AdditionProvider for Provider {
        type Set = Extra;
    }

    #[test]
    fn additions_are_not_available_by_default() {
        assert_eq!(Provider.additions(), Extra::empty());
        assert_eq!(
            Provider.require_additions(Extra::EVENTUAL_MONITORING).unwrap_err().missing(),
            Extra::EVENTUAL_MONITORING
        );
        assert_eq!(Extra::ALL.bits(), 1);
        assert_eq!(Extra::from_bits(2), None);
    }
}

/// A conjunction of mandatory flags and an optional disjunction of alternatives.
///
/// An empty alternative set imposes no additional constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Requirements<S> {
    all: S,
    any: S,
}

/// Diagnostic for a failed compound requirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequirementFailure<S> {
    /// Mandatory flags that were absent.
    pub missing_all: S,
    /// Alternative flags, if none of them were available.
    pub unsatisfied_any: S,
    /// Snapshot used for evaluation.
    pub available: S,
}

impl<S: CapabilitySet> Requirements<S> {
    /// Constructs a requirement with mandatory flags only.
    pub fn all(required: S) -> Self {
        Self {
            all: required,
            any: S::empty(),
        }
    }

    /// Requires at least one of these alternatives in addition to mandatory flags.
    pub fn with_any(mut self, alternatives: S) -> Self {
        self.any = alternatives;
        self
    }

    /// Evaluates both clauses against the same snapshot.
    #[inline]
    pub fn evaluate(self, available: S) -> Result<(), RequirementFailure<S>> {
        let missing_all = self.all.difference(available);
        let empty = S::empty();
        let unsatisfied_any = if self.any.intersection(available) == empty {
            self.any
        } else {
            empty
        };
        if missing_all == empty && unsatisfied_any == empty {
            Ok(())
        } else {
            Err(RequirementFailure {
                missing_all,
                unsatisfied_any,
                available,
            })
        }
    }
}

impl<S: core::fmt::Debug> core::fmt::Display for RequirementFailure<S> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "missing mandatory flags: {:?}; unsatisfied alternatives: {:?}",
            self.missing_all, self.unsatisfied_any
        )
    }
}

impl<S: core::fmt::Debug> core::error::Error for RequirementFailure<S> {}

#[cfg(test)]
mod requirement_tests {
    use super::*;

    capabilities! {
        Flags: u32 {
            A = 1,
            B = 2,
            C = 4,
        }
    }

    #[test]
    fn exhaustive_compound_requirements() {
        for all in 0..8 {
            for any in 0..8 {
                for available in 0..8 {
                    let result = Requirements::all(Flags::from_bits(all).unwrap())
                        .with_any(Flags::from_bits(any).unwrap())
                        .evaluate(Flags::from_bits(available).unwrap());
                    let missing = all & !available;
                    let alternatives = if any & available == 0 { any } else { 0 };
                    match result {
                        Ok(()) => assert_eq!(missing | alternatives, 0),
                        Err(error) => {
                            assert_ne!(missing | alternatives, 0);
                            assert_eq!(error.missing_all.bits(), missing);
                            assert_eq!(error.unsatisfied_any.bits(), alternatives);
                            assert_eq!(error.available.bits(), available);
                        }
                    }
                }
            }
        }
        assert_eq!(Flags::ALL.bits(), 7);
        assert_eq!(Flags::A.union(Flags::B).union(Flags::C), Flags::ALL);
    }
}

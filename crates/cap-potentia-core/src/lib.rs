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
    #[inline]
    fn contains(self, requested: Self) -> bool {
        self.intersection(requested) == requested
    }
    /// Requires every requested flag.
    #[inline]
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

/// Static metadata for a single declared flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flag<S> {
    /// Stable Rust declaration name.
    pub name: &'static str,
    /// Single-bit value.
    pub value: S,
}

/// A set with statically declared flag metadata.
pub trait DescribedSet: CapabilitySet + 'static {
    /// All enabled declarations, in declaration order.
    const FLAGS: &'static [Flag<Self>];

    /// Iterates over enabled flags without allocating.
    #[inline]
    fn enabled(self) -> impl Iterator<Item = &'static Flag<Self>> {
        Self::FLAGS
            .iter()
            .filter(move |flag| self.contains(flag.value))
    }

    /// Looks up a declaration by its exact name.
    fn named(name: &str) -> Option<Self> {
        Self::FLAGS
            .iter()
            .find(|flag| flag.name == name)
            .map(|flag| flag.value)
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
    #[inline]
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
    #[inline]
    fn require(&self, requested: Self::Set) -> Result<(), Unsupported<Self::Set>> {
        self.capabilities().require(requested)
    }
    /// Checks whether all requested capabilities are available.
    #[inline]
    fn supports(&self, requested: Self::Set) -> bool {
        self.capabilities().contains(requested)
    }
}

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
                assert_eq!(left.intersects(right), a & b != 0);
                assert_eq!(left.is_empty(), a == 0);
                assert_eq!(left.count(), a.count_ones());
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
        assert!(Provider.additions().is_empty());
        assert!(!Provider.additions().intersects(Extra::EVENTUAL_MONITORING));
        assert!(Extra::ALL.contains(Extra::EVENTUAL_MONITORING));
        assert_eq!(Extra::ALL.count(), 1);
        assert_eq!(
            Provider
                .require_additions(Extra::EVENTUAL_MONITORING)
                .unwrap_err()
                .missing(),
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
    #[inline]
    pub fn all(required: S) -> Self {
        Self {
            all: required,
            any: S::empty(),
        }
    }

    /// Requires at least one of these alternatives in addition to mandatory flags.
    #[inline]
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
                    let observed = Flags::from_bits(available).unwrap();
                    let mandatory = Flags::from_bits(all).unwrap();
                    let alternatives = Flags::from_bits(any).unwrap();
                    assert_eq!(observed.contains(mandatory), missing == 0);
                    assert_eq!(observed.intersects(alternatives), available & any != 0);
                    assert_eq!(observed.count(), available.count_ones());
                    assert_eq!(observed.is_empty(), available == 0);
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

/// Constructs a typed set in a const context, including an empty set.
#[macro_export]
macro_rules! capability_set {
    ($domain:ty; $($flag:ident),* $(,)?) => {
        <$domain>::empty() $(.union(<$domain>::$flag))*
    };
}

/// Constructs mandatory and alternative requirements for one domain.
#[macro_export]
macro_rules! requirements {
    ($domain:ty; all: [$($all:ident),* $(,)?], any: [$($any:ident),* $(,)?] $(,)?) => {
        $crate::Requirements::all($crate::capability_set!($domain; $($all),*))
            .with_any($crate::capability_set!($domain; $($any),*))
    };
}

#[cfg(test)]
mod ergonomic_tests {
    capabilities! { Flags: u64 { A = 1, B = 2, C = 4 } }
    const AB: Flags = capability_set!(Flags; A, B);

    #[test]
    fn const_sets_and_operators() {
        assert_eq!(AB, Flags::A | Flags::B);
        assert_eq!(AB & Flags::B, Flags::B);
        assert_eq!(AB - Flags::A, Flags::B);
        assert_eq!(!AB, Flags::C);
        assert_eq!(AB.count(), 2);
        assert!(AB.intersects(Flags::A));
        assert!(AB.contains(Flags::B));
        assert!(capability_set!(Flags;).is_empty());
        assert_eq!(Flags::from_bits(AB.bits()), Some(AB));
        assert!(
            requirements!(Flags; all: [A], any: [B, C])
                .evaluate(AB)
                .is_ok()
        );
    }
}

/// Common imports for consumers of the capability engine.
pub mod prelude {
    pub use crate::{
        AdditionProvider, AdditionSet, CapabilityProvider, CapabilitySet, DescribedSet, Flag,
        NativeSet, RequirementFailure, Requirements, Snapshot, Unsupported, addition_provider,
        additions, capabilities, capability_provider, capability_set, requirements,
    };
    pub use crate::{
        Availability, AvailabilityProvider, ContextError, InvalidAvailability, Unavailable,
        require_for,
    };
    pub use crate::{Expression, capability_expr};
}

#[cfg(test)]
mod conditional_tests {
    capabilities! {
        Flags: u32 {
            /// Always present.
            A = 1,
            #[cfg(any())]
            DISABLED = 2,
            #[cfg(all())]
            /// Enabled at compile time.
            B = 4,
        }
    }

    #[test]
    fn disabled_flags_are_not_in_the_mask() {
        assert_eq!(Flags::ALL.bits(), 5);
        assert_eq!(Flags::from_bits(2), None);
        assert_eq!(Flags::A.union(Flags::B), Flags::ALL);
        assert!(Flags::ALL.contains(Flags::A));
        assert!(Flags::ALL.intersects(Flags::B));
        assert_eq!(Flags::ALL.intersection(Flags::A), Flags::A);
        assert_eq!(Flags::ALL.count(), 2);
        assert!(Flags::empty().is_empty());
    }
}

/// Implements a native capability provider using an explicit expression.
#[macro_export]
macro_rules! capability_provider {
    ($provider:ty, $domain:ty, |$this:ident| $body:expr $(,)?) => {
        impl $crate::CapabilityProvider for $provider {
            type Set = $domain;
            #[inline]
            fn capabilities(&self) -> Self::Set {
                let $this = self;
                $body
            }
        }
    };
}

/// Implements an addition provider using an explicit expression.
#[macro_export]
macro_rules! addition_provider {
    ($provider:ty, $domain:ty, |$this:ident| $body:expr $(,)?) => {
        impl $crate::AdditionProvider for $provider {
            type Set = $domain;
            #[inline]
            fn additions(&self) -> Self::Set {
                let $this = self;
                $body
            }
        }
    };
}

#[cfg(test)]
mod metadata_tests {
    use super::*;

    capabilities! { Flags: u32 { A = 1, #[cfg(any())] HIDDEN = 2, B = 4 } }
    additions! { Extra: u32 { FALLBACK = 1 } }

    struct Provider(Flags, Extra);
    capability_provider!(Provider, Flags, |p| p.0);
    addition_provider!(Provider, Extra, |p| p.1);

    #[test]
    fn metadata_and_providers() {
        let p = Provider(Flags::A, Extra::FALLBACK);
        assert!(p.supports(Flags::A));
        assert!(!p.supports(Flags::B));
        assert!(p.capabilities().contains(Flags::A));
        assert!(p.additions().contains(Extra::FALLBACK));
        assert!(p.require_additions(Extra::FALLBACK).is_ok());
        assert_eq!(Flags::FLAGS.len(), 2);
        assert_eq!(Flags::named("HIDDEN"), None);
        assert_eq!(Flags::named("B"), Some(Flags::B));
        assert_eq!(p.capabilities().enabled().next().unwrap().name, "A");
        assert_eq!(Flags::ALL.enabled().count(), 2);
        assert_eq!(Flags::from_bits(2), None);
        assert!(Flags::empty().is_empty());
        assert_eq!(Flags::ALL.bits(), 5);
        assert_eq!(Flags::ALL.count(), 2);
        assert!(Flags::ALL.intersects(Flags::A));
        assert_eq!(Extra::ALL.bits(), 1);
        assert_eq!(Extra::from_bits(2), None);
        assert!(Extra::empty().is_empty());
        assert_eq!(Extra::ALL.count(), 1);
        assert!(Extra::ALL.intersects(Extra::FALLBACK));
    }
}

/// One explicitly captured view of a component's native and optional support.
///
/// Capturing both sets does not promise atomic observation by the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Snapshot<N, A> {
    /// Native support.
    pub native: N,
    /// Available but not automatically activated additions.
    pub additions: A,
}

impl<N: NativeSet, A: AdditionSet> Snapshot<N, A> {
    /// Captures each provider exactly once.
    #[inline]
    pub fn capture<P>(provider: &P) -> Self
    where
        P: CapabilityProvider<Set = N> + AdditionProvider<Set = A> + ?Sized,
    {
        Self {
            native: provider.capabilities(),
            additions: provider.additions(),
        }
    }

    /// Combines independent observations when either component can serve a request.
    #[inline]
    pub fn union(self, other: Self) -> Self {
        Self {
            native: self.native.union(other.native),
            additions: self.additions.union(other.additions),
        }
    }

    /// Retains only support common to both components.
    #[inline]
    pub fn intersection(self, other: Self) -> Self {
        Self {
            native: self.native.intersection(other.native),
            additions: self.additions.intersection(other.additions),
        }
    }
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;
    use core::cell::Cell;

    capabilities! { pub Native: u8 { READ = 1, WRITE = 2 } }
    additions! { pub Extra: u8 { EVENTUAL = 1 } }

    struct Provider(Cell<u32>, Cell<u32>);
    capability_provider!(Provider, Native, |p| {
        p.0.set(p.0.get() + 1);
        Native::READ
    });
    addition_provider!(Provider, Extra, |p| {
        p.1.set(p.1.get() + 1);
        Extra::EVENTUAL
    });

    #[test]
    fn snapshot_preserves_independent_tiers() {
        let p = Provider(Cell::new(0), Cell::new(0));
        let first = Snapshot::capture(&p);
        assert_eq!((p.0.get(), p.1.get()), (1, 1));
        let second = Snapshot {
            native: Native::WRITE,
            additions: Extra::empty(),
        };
        assert_eq!(first.union(second).native, Native::ALL);
        assert_eq!(first.union(second).additions, Extra::EVENTUAL);
        assert_eq!(first.intersection(second).native, Native::empty());
        assert_eq!(first.intersection(second).additions, Extra::empty());
        assert!(first.native.contains(Native::READ));
        assert!(!first.native.intersects(Native::WRITE));
        assert_eq!(first.native.count(), 1);
        assert!(first.intersection(second).native.is_empty());
        assert_eq!(Native::from_bits(first.native.bits()), Some(first.native));
        assert!(first.additions.contains(Extra::EVENTUAL));
        assert!(first.additions.intersects(Extra::EVENTUAL));
        assert_eq!(first.additions.count(), 1);
        assert!(first.intersection(second).additions.is_empty());
        assert_eq!(
            Extra::from_bits(first.additions.bits()),
            Some(first.additions)
        );
    }
}

/// A borrowed logical expression over a single capability domain.
///
/// Evaluation short-circuits and does not allocate. Expression depth is
/// controlled by the caller; this is not a parser for untrusted input.
#[derive(Debug, Clone, Copy)]
pub enum Expression<'a, S> {
    /// Every flag in the set must be present.
    All(S),
    /// At least one flag in the set must be present.
    Any(S),
    /// Every child expression must hold.
    And(&'a [Self]),
    /// At least one child expression must hold.
    Or(&'a [Self]),
    /// The child expression must not hold.
    Not(&'a Self),
}

impl<S: CapabilitySet> Expression<'_, S> {
    /// Evaluates against one immutable support snapshot.
    #[inline]
    pub fn matches(&self, available: S) -> bool {
        match self {
            Self::All(required) => available.contains(*required),
            Self::Any(required) => available.intersection(*required) != S::empty(),
            Self::And(children) => children.iter().all(|child| child.matches(available)),
            Self::Or(children) => children.iter().any(|child| child.matches(available)),
            Self::Not(child) => !child.matches(available),
        }
    }
}

/// Constructs a borrowed logical capability expression.
///
/// Bind the result in the scope where its temporary child arrays live.
#[macro_export]
macro_rules! capability_expr {
    (all($set:expr)) => { $crate::Expression::All($set) };
    (any($set:expr)) => { $crate::Expression::Any($set) };
    (and($($kind:ident($($args:tt)*)),* $(,)?)) => {
        $crate::Expression::And(&[$($crate::capability_expr!($kind($($args)*))),*])
    };
    (or($($kind:ident($($args:tt)*)),* $(,)?)) => {
        $crate::Expression::Or(&[$($crate::capability_expr!($kind($($args)*))),*])
    };
    (not($kind:ident($($args:tt)*))) => {
        $crate::Expression::Not(&$crate::capability_expr!($kind($($args)*)))
    };
}

#[cfg(test)]
mod expression_tests {
    use super::*;

    capabilities! { pub Flags: u8 { A = 1, B = 2, C = 4 } }

    #[test]
    fn nested_expressions() {
        let expr = capability_expr!(and(all(Flags::A), or(all(Flags::B), not(any(Flags::C)))));
        for bits in 0..8 {
            let available = Flags::from_bits(bits).unwrap();
            assert_eq!(available.bits(), bits);
            assert_eq!(available.count(), bits.count_ones());
            assert_eq!(available.is_empty(), bits == 0);
            assert_eq!(available.contains(Flags::A), bits & 1 != 0);
            assert_eq!(available.intersects(Flags::C), bits & 4 != 0);
            assert_eq!(
                expr.matches(available),
                bits & 1 != 0 && (bits & 2 != 0 || bits & 4 == 0)
            );
        }
        assert!(Expression::And(&[]).matches(Flags::empty()));
        assert!(!Expression::Or(&[]).matches(Flags::ALL));
        assert!(!Expression::Any(Flags::empty()).matches(Flags::ALL));
    }
}

/// Contextual support, separating implementation, readiness and authorization.
///
/// Construction rejects observations that contradict the declared support.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Availability<S> {
    supported: S,
    ready: S,
    authorized: S,
}

/// Inconsistent contextual support observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidAvailability<S> {
    /// Ready flags outside the supported set.
    pub unsupported_ready: S,
    /// Authorized flags outside the supported set.
    pub unsupported_authorized: S,
}

/// Independent reasons why a request cannot currently execute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable<S> {
    /// Flags not implemented.
    pub unsupported: S,
    /// Supported flags not currently ready.
    pub not_ready: S,
    /// Supported flags without authorization.
    pub unauthorized: S,
}

impl<S: CapabilitySet> Availability<S> {
    /// Validates an observation. Readiness and authorization are independent.
    #[inline]
    pub fn new(supported: S, ready: S, authorized: S) -> Result<Self, InvalidAvailability<S>> {
        let unsupported_ready = ready.difference(supported);
        let unsupported_authorized = authorized.difference(supported);
        if unsupported_ready != S::empty() || unsupported_authorized != S::empty() {
            return Err(InvalidAvailability {
                unsupported_ready,
                unsupported_authorized,
            });
        }
        Ok(Self {
            supported,
            ready,
            authorized,
        })
    }

    /// Returns implemented capabilities.
    #[inline]
    pub fn supported(self) -> S {
        self.supported
    }

    /// Returns currently ready capabilities.
    #[inline]
    pub fn ready(self) -> S {
        self.ready
    }

    /// Returns currently authorized capabilities.
    #[inline]
    pub fn authorized(self) -> S {
        self.authorized
    }

    /// Returns the intersection of readiness and authorization.
    #[inline]
    pub fn executable(self) -> S {
        self.ready.intersection(self.authorized)
    }

    /// Diagnoses a request without attempting the underlying operation.
    #[inline]
    pub fn require(self, requested: S) -> Result<(), Unavailable<S>> {
        if self.executable().contains(requested) {
            return Ok(());
        }
        let supported = requested.intersection(self.supported);
        Err(Unavailable {
            unsupported: requested.difference(self.supported),
            not_ready: supported.difference(self.ready),
            unauthorized: supported.difference(self.authorized),
        })
    }
}

#[cfg(test)]
mod availability_tests {
    use super::*;

    capabilities! { pub Flags: u8 { A = 1, B = 2, C = 4 } }

    #[test]
    fn exhaustive_contexts() {
        for supported in 0..8 {
            for ready in 0..8 {
                for authorized in 0..8 {
                    let result = Availability::new(
                        Flags::from_bits(supported).unwrap(),
                        Flags::from_bits(ready).unwrap(),
                        Flags::from_bits(authorized).unwrap(),
                    );
                    if (ready | authorized) & !supported != 0 {
                        let error = result.unwrap_err();
                        assert_eq!(error.unsupported_ready.bits(), ready & !supported);
                        assert_eq!(error.unsupported_authorized.bits(), authorized & !supported);
                        continue;
                    }
                    let context = result.unwrap();
                    assert_eq!(context.supported().bits(), supported);
                    assert_eq!(context.ready().bits(), ready);
                    assert_eq!(context.authorized().bits(), authorized);
                    let executable = context.executable();
                    assert_eq!(executable.is_empty(), ready & authorized == 0);
                    assert_eq!(executable.count(), (ready & authorized).count_ones());
                    assert_eq!(executable.contains(Flags::A), ready & authorized & 1 != 0);
                    assert_eq!(executable.intersects(Flags::C), ready & authorized & 4 != 0);
                    for requested in 0..8 {
                        let result = context.require(Flags::from_bits(requested).unwrap());
                        if requested & !(ready & authorized) == 0 {
                            assert!(result.is_ok());
                        } else {
                            let error = result.unwrap_err();
                            assert_eq!(error.unsupported.bits(), requested & !supported);
                            assert_eq!(error.not_ready.bits(), requested & supported & !ready);
                            assert_eq!(
                                error.unauthorized.bits(),
                                requested & supported & !authorized
                            );
                        }
                    }
                }
            }
        }
        assert_eq!(Flags::A | Flags::B | Flags::C, Flags::ALL);
    }
}

impl<S: core::fmt::Debug> core::fmt::Display for InvalidAvailability<S> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "unsupported ready flags: {:?}; unsupported authorized flags: {:?}",
            self.unsupported_ready, self.unsupported_authorized
        )
    }
}

impl<S: core::fmt::Debug> core::error::Error for InvalidAvailability<S> {}

impl<S: core::fmt::Debug> core::fmt::Display for Unavailable<S> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "unsupported: {:?}; not ready: {:?}; unauthorized: {:?}",
            self.unsupported, self.not_ready, self.unauthorized
        )
    }
}

impl<S: core::fmt::Debug> core::error::Error for Unavailable<S> {}

#[cfg(test)]
mod collection_tests {
    capabilities! { pub Flags: u128 { A = 1, B = 1 << 127 } }

    #[test]
    fn assignment_and_collection() {
        let mut flags = Flags::empty();
        flags |= Flags::A;
        flags |= Flags::B;
        assert_eq!(flags, Flags::ALL);
        flags &= Flags::B;
        assert_eq!(flags, Flags::B);
        flags -= Flags::B;
        assert!(flags.is_empty());
        let collected: Flags = [Flags::A, Flags::B, Flags::A].into_iter().collect();
        assert_eq!(collected, Flags::ALL);
        assert_eq!(collected.bits(), 1 | (1 << 127));
        assert_eq!(collected.count(), 2);
        assert!(collected.intersects(Flags::B));
        assert!(collected.contains(Flags::A | Flags::B));
        assert_eq!(Flags::from_bits(2), None);
    }
}

/// A context provider for a particular operation target.
///
/// Unknown or failed observations are represented by the provider's error,
/// rather than silently treating them as denied permissions.
pub trait AvailabilityProvider {
    /// Domain-specific set.
    type Set: CapabilitySet;
    /// Target being inspected.
    type Target: ?Sized;
    /// Observation failure.
    type Error;

    /// Observes support, readiness and authorization for the target.
    fn availability(&self, target: &Self::Target) -> Result<Availability<Self::Set>, Self::Error>;
}

/// Failure to observe or satisfy a contextual requirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextError<S, E> {
    /// The provider could not obtain a trustworthy observation.
    Observation(E),
    /// The observed context does not satisfy the request.
    Requirement(Unavailable<S>),
}

/// Checks a contextual requirement using exactly one provider observation.
#[inline]
pub fn require_for<P: AvailabilityProvider + ?Sized>(
    provider: &P,
    target: &P::Target,
    requested: P::Set,
) -> Result<(), ContextError<P::Set, P::Error>> {
    provider
        .availability(target)
        .map_err(ContextError::Observation)?
        .require(requested)
        .map_err(ContextError::Requirement)
}

#[cfg(test)]
mod context_provider_tests {
    use super::*;
    use core::cell::Cell;

    capabilities! { pub Flags: u8 { READ = 1, WRITE = 2 } }

    struct Provider(Cell<u32>);
    impl AvailabilityProvider for Provider {
        type Set = Flags;
        type Target = str;
        type Error = u8;

        fn availability(&self, target: &str) -> Result<Availability<Flags>, u8> {
            self.0.set(self.0.get() + 1);
            if target == "unknown" {
                return Err(7);
            }
            Ok(Availability::new(Flags::ALL, Flags::ALL, Flags::READ).unwrap())
        }
    }

    #[test]
    fn observation_failure_is_not_denial() {
        let p = Provider(Cell::new(0));
        assert_eq!(require_for(&p, "known", Flags::READ), Ok(()));
        assert_eq!(
            require_for(&p, "unknown", Flags::READ),
            Err(ContextError::Observation(7))
        );
        match require_for(&p, "known", Flags::WRITE) {
            Err(ContextError::Requirement(error)) => assert_eq!(error.unauthorized, Flags::WRITE),
            other => panic!("unexpected result: {other:?}"),
        }
        assert_eq!(p.0.get(), 3);
        let known = p.availability("known").unwrap();
        let executable = known.executable();
        assert!(!executable.is_empty());
        assert!(!executable.intersects(Flags::WRITE));
        assert_eq!(executable.count(), 1);
        assert_eq!(Flags::from_bits(executable.bits()), Some(Flags::READ));
    }
}

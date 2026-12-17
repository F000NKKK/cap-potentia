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
    type Set: CapabilitySet;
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

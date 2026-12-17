use crate::Unsupported;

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

/// Marker for native capability sets.
pub trait NativeSet: CapabilitySet {}

/// Marker for explicitly opted-in alternative guarantees.
pub trait AdditionSet: CapabilitySet {}

use crate::{AdditionSet, CapabilitySet, NativeSet, Unsupported};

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

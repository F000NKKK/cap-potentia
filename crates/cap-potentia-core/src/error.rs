use crate::CapabilitySet;

/// A failed capability requirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unsupported<S> {
    pub(crate) requested: S,
    pub(crate) available: S,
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

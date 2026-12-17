use crate::{AdditionProvider, AdditionSet, CapabilityProvider, NativeSet, CapabilitySet};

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

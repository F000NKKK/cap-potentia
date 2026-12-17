use crate::{CapabilitySet, Expression};

/// A precomputed predicate over a caller-selected set of independent flags.
///
/// Preparation evaluates every subset once. Lookup is exact for snapshots
/// containing only the selected flags. Storage is bounded by the caller.
#[derive(Debug, Clone, Copy)]
pub struct PreparedExpression<S, const N: usize> {
    flags: [S; N],
    accepted: u64,
    domain: S,
}

impl<S: CapabilitySet, const N: usize> PreparedExpression<S, N> {
    /// Returns None for more than six flags, empty flags or overlapping flags.
    ///
    /// Supplied groups must be nonempty and disjoint. Partial groups are rejected at lookup.
    pub fn new(expression: &Expression<'_, S>, flags: [S; N]) -> Option<Self> {
        if N > 6 {
            return None;
        }
        let mut domain = S::empty();
        for flag in flags {
            if flag == S::empty() || domain.intersection(flag) != S::empty() {
                return None;
            }
            domain = domain.union(flag);
        }
        let mut accepted = 0u64;
        for index in 0..(1usize << N) {
            let mut available = S::empty();
            for (bit, flag) in flags.iter().enumerate() {
                if index & (1 << bit) != 0 {
                    available = available.union(*flag);
                }
            }
            if expression.matches(available) {
                accepted |= 1u64 << index;
            }
        }
        Some(Self {
            flags,
            accepted,
            domain,
        })
    }

    /// Returns None for snapshots outside the prepared domain or containing
    /// only part of a supplied flag.
    #[inline]
    pub fn matches(&self, available: S) -> Option<bool> {
        if !self.domain.contains(available) {
            return None;
        }
        let mut index = 0usize;
        for (bit, flag) in self.flags.iter().enumerate() {
            let present = available.intersection(*flag);
            if present == *flag {
                index |= 1 << bit;
            } else if present != S::empty() {
                return None;
            }
        }
        Some(self.accepted & (1u64 << index) != 0)
    }
}

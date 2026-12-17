use crate::CapabilitySet;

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

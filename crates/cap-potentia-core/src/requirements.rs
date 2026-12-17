use crate::CapabilitySet;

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

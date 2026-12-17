//! Common imports for consumers.

pub use crate::{
    AdditionProvider, AdditionSet, CapabilityProvider, CapabilitySet, DescribedSet, Flag,
    NativeSet, RequirementFailure, Requirements, Snapshot, Unsupported, addition_provider,
    additions, capabilities, capability_provider, capability_set, requirements,
};
pub use crate::{
    Availability, AvailabilityProvider, ContextError, InvalidAvailability, Unavailable, require_for,
};
pub use crate::{Expression, capability_expr, capability_matches};
pub use crate::PreparedExpression;

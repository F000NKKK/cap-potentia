#![no_std]
#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]
pub use cap_potentia_core::{
    AdditionProvider, AdditionSet, Availability, AvailabilityProvider, CapabilityProvider,
    CapabilitySet, ContextError, DescribedSet, Expression, Flag, InvalidAvailability, NativeSet,
    PreparedExpression, RequirementFailure, Requirements, Snapshot, Unavailable, Unsupported, addition_provider,
    additions, capabilities, capability_expr, capability_matches, capability_provider, capability_set,
    prelude, require_for, requirements,
};

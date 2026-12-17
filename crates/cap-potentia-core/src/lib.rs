#![no_std]
#![forbid(unsafe_code)]
//! Portable, domain-typed capability requirements.

mod availability;
mod error;
mod expression;
mod macros;
mod metadata;
mod prepared;
mod provider;
mod requirements;
mod set;
mod snapshot;

pub mod prelude;

pub use availability::{
    Availability, AvailabilityProvider, ContextError, InvalidAvailability, Unavailable, require_for,
};
pub use error::Unsupported;
pub use expression::Expression;
pub use metadata::{DescribedSet, Flag};
pub use prepared::PreparedExpression;
pub use provider::{AdditionProvider, CapabilityProvider};
pub use requirements::{RequirementFailure, Requirements};
pub use set::{AdditionSet, CapabilitySet, NativeSet};
pub use snapshot::Snapshot;

#[cfg(test)]
mod tests;

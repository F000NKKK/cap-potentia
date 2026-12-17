#![no_std]
#![forbid(unsafe_code)]
//! Portable, domain-typed capability requirements.

mod availability;
mod error;
mod expression;
mod macros;
mod metadata;
mod provider;
mod requirements;
mod set;
mod snapshot;

pub mod prelude;

pub use availability::*;
pub use error::*;
pub use expression::*;
pub use metadata::*;
pub use provider::*;
pub use requirements::*;
pub use set::*;
pub use snapshot::*;

#[cfg(test)]
mod tests;

//! # Kernel::Identity::Checks: canonical text and validation
//!
//! Router for the check children; each child owns its contract.

#[path = "Canonical.rs"]
pub mod Canonical;

#[path = "OneOf.rs"]
pub mod OneOf;

#[path = "Require.rs"]
pub mod Require;

#[path = "Sealed.rs"]
pub mod Sealed;

#[path = "Unique.rs"]
pub mod Unique;

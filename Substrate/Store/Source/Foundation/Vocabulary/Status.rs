//! # Store::Foundation::Vocabulary::Status: the status words the surface inventory rows carry
//!
//! Used by: Store (`Mechanism`, `Surface` validation and census), Maintain
//! (inventory projections).
//!
//! ## Contract
//!
//! - Declares one leaf per constant of the `Status` vocabulary; each leaf holds
//!   one nameless `Const` naming its exact value.
//!   Leaves: `Derived`, `Pending`, `Excluded`, `Declared`, `Observed`, `Hole`.
//!
//! ## Limits
//!
//! - Each leaf is a constant declaration; no runtime behavior.

pub mod Derived;
pub mod Pending;
pub mod Excluded;
pub mod Declared;
pub mod Observed;
pub mod Hole;

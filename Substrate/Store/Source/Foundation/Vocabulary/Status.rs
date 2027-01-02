//! # Store::Foundation::Vocabulary::Status: the status words the surface inventory rows carry
//!
//! Used by: Store (`Mechanism`, `Surface` validation and census), Maintain
//! (inventory projections).
//!
//! ## Contract
//!
//! - Declares one leaf per constant of the `Status` vocabulary; each leaf holds
//!   one nameless `Const` naming its exact value. Leaves: `Derived`, `Pending`,
//!   `Excluded`, `Declared`, `Observed`, `Hole`.
//!
//! ## Limits
//!
//! - Each leaf is a constant declaration; no runtime behavior.

#[path = "Status/Derived.rs"]
pub mod Derived;

#[path = "Status/Pending.rs"]
pub mod Pending;

#[path = "Status/Excluded.rs"]
pub mod Excluded;

#[path = "Status/Declared.rs"]
pub mod Declared;

#[path = "Status/Observed.rs"]
pub mod Observed;

#[path = "Status/Hole.rs"]
pub mod Hole;

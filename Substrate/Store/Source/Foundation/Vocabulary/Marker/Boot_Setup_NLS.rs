//! # Store::Foundation::Vocabulary::Marker::Boot_Setup_NLS: the boot mark before `setupNLS(configuration)`
//!
//! ## Contract
//!
//! - `Const`: `land:wb:setupNLS`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The boot mark before `setupNLS(configuration)`.
///
/// Used by: Rest (`Boot/Backfill.ts`).
pub const Const: &str = "land:wb:setupNLS";

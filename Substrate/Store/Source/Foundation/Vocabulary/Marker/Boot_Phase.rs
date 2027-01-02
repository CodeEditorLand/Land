//! # Store::Foundation::Vocabulary::Marker::Boot_Phase: the phase mark prefix emitted by `lifecycle:advancePhase` calls
//!
//! ## Contract
//!
//! - `Const`: `land:wb:phase:`; the marker this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The phase mark prefix emitted by `lifecycle:advancePhase` calls.
///
/// Used by: Rest (`Boot/Main.ts`).
pub const Const: &str = "land:wb:phase:";

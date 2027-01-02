//! # Store::Foundation::Vocabulary::IPC::Lifecycle::Advance_Phase: the method that advances the boot phase
//!
//! ## Contract
//!
//! - `Const`: `lifecycle:advancePhase`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The method that advances the boot phase.
///
/// Used by: Mountain (lifecycle), Rest (`Boot/Main.ts`).
pub const Const: &str = "lifecycle:advancePhase";

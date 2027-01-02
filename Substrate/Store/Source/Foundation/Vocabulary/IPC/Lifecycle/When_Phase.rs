//! # Store::Foundation::Vocabulary::IPC::Lifecycle::When_Phase: the method that resolves when the boot reaches a phase
//!
//! ## Contract
//!
//! - `Const`: `lifecycle:whenPhase`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The method that resolves when the boot reaches a phase.
///
/// Used by: Mountain (`Lifecycle::Router`), Wind (lifecycle service).
pub const Const: &str = "lifecycle:whenPhase";

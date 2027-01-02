//! # Store::Foundation::Vocabulary::IPC::Lifecycle::Get_Phase: the method that reads the current boot phase
//!
//! ## Contract
//!
//! - `Const`: `lifecycle:getPhase`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The method that reads the current boot phase.
///
/// Used by: Mountain (`Lifecycle::Router`), Wind (lifecycle service).
pub const Const: &str = "lifecycle:getPhase";

//! # Store::Foundation::Vocabulary::IPC::Lifecycle::Set_Phase: the method that sets the boot phase by name
//!
//! ## Contract
//!
//! - `Const`: `lifecycle:setPhase`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The method that sets the boot phase by name.
///
/// Used by: Mountain (`Lifecycle::Router`), Wind (lifecycle service).
pub const Const: &str = "lifecycle:setPhase";

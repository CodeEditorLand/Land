//! # Store::Foundation::Vocabulary::IPC::Lifecycle::Request_Shutdown: the method that requests a clean shutdown
//!
//! ## Contract
//!
//! - `Const`: `lifecycle:requestShutdown`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The method that requests a clean shutdown.
///
/// Used by: Mountain (`Lifecycle::Router`), Wind (lifecycle service).
pub const Const: &str = "lifecycle:requestShutdown";

//! # Store::Foundation::Vocabulary::Mechanism::Register_Shared_Process_Remote_Service: a shared-process remote service declaration
//!
//! ## Contract
//!
//! - `Const`: `registerSharedProcessRemoteService`; the mechanism id this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A shared-process remote service declaration.
///
/// Used by: Store (Mechanism rows).
pub const Const: &str = "registerSharedProcessRemoteService";

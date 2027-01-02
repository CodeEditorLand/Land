//! # Store::Foundation::Vocabulary::Mechanism::Register_Main_Process_Remote_Service: a main-process remote service declaration
//!
//! ## Contract
//!
//! - `Const`: `registerMainProcessRemoteService`; the mechanism id this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// A main-process remote service declaration.
///
/// Used by: Store (Mechanism rows).
pub const Const: &str = "registerMainProcessRemoteService";

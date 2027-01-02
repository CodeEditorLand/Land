//! # Store::Foundation::Vocabulary::IPC::Debug::Stop_Debugging: wire method `debug:stopDebugging`
//!
//! ## Contract
//!
//! - `Const`: `debug:stopDebugging`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `debug:stopDebugging`.
///
/// Used by: Mountain (`WindServiceHandlers/Debug.rs`), Wind (`debug`).
pub const Const: &str = "debug:stopDebugging";

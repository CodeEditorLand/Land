//! # Store::Foundation::Vocabulary::IPC::Debug::Start_Debugging: wire method `debug:startDebugging`
//!
//! ## Contract
//!
//! - `Const`: `debug:startDebugging`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `debug:startDebugging`.
///
/// Used by: Mountain (`WindServiceHandlers/Debug.rs`), Wind (`debug`).
pub const Const: &str = "debug:startDebugging";

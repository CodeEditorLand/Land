//! # Store::Foundation::Vocabulary::IPC::Debug::Get_Sessions: wire method `debug:getSessions`
//!
//! ## Contract
//!
//! - `Const`: `debug:getSessions`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `debug:getSessions`.
///
/// Used by: Mountain (`WindServiceHandlers/Debug.rs`), Wind (`debug`).
pub const Const: &str = "debug:getSessions";

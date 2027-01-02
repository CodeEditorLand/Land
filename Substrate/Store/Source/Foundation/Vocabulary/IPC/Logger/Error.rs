//! # Store::Foundation::Vocabulary::IPC::Logger::Error: wire method `logger:error`
//!
//! ## Contract
//!
//! - `Const`: `logger:error`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:error`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:error";

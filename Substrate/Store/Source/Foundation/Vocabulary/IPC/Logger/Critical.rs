//! # Store::Foundation::Vocabulary::IPC::Logger::Critical: wire method `logger:critical`
//!
//! ## Contract
//!
//! - `Const`: `logger:critical`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:critical`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:critical";

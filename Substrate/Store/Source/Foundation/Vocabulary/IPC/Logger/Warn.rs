//! # Store::Foundation::Vocabulary::IPC::Logger::Warn: wire method `logger:warn`
//!
//! ## Contract
//!
//! - `Const`: `logger:warn`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:warn`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:warn";

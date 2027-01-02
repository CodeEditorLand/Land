//! # Store::Foundation::Vocabulary::IPC::Logger::Log: wire method `logger:log`
//!
//! ## Contract
//!
//! - `Const`: `logger:log`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:log`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:log";

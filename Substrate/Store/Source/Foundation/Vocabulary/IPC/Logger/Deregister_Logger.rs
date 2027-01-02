//! # Store::Foundation::Vocabulary::IPC::Logger::Deregister_Logger: wire method `logger:deregisterLogger`
//!
//! ## Contract
//!
//! - `Const`: `logger:deregisterLogger`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:deregisterLogger`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:deregisterLogger";

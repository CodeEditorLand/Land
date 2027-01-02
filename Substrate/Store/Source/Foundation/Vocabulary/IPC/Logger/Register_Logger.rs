//! # Store::Foundation::Vocabulary::IPC::Logger::Register_Logger: wire method `logger:registerLogger`
//!
//! ## Contract
//!
//! - `Const`: `logger:registerLogger`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:registerLogger`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:registerLogger";

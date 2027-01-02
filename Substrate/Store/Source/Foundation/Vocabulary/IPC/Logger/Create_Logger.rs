//! # Store::Foundation::Vocabulary::IPC::Logger::Create_Logger: wire method `logger:createLogger`
//!
//! ## Contract
//!
//! - `Const`: `logger:createLogger`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:createLogger`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:createLogger";

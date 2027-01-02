//! # Store::Foundation::Vocabulary::IPC::Log::Register_Logger: wire method `log:registerLogger`
//!
//! ## Contract
//!
//! - `Const`: `log:registerLogger`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `log:registerLogger`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`log`).
pub const Const: &str = "log:registerLogger";

//! # Store::Foundation::Vocabulary::IPC::Log::Create_Logger: wire method `log:createLogger`
//!
//! ## Contract
//!
//! - `Const`: `log:createLogger`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `log:createLogger`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`log`).
pub const Const: &str = "log:createLogger";

//! # Store::Foundation::Vocabulary::IPC::Diagnostic::Log: the method that records a diagnostic line
//!
//! ## Contract
//!
//! - `Const`: `diagnostic:log`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The method that records a diagnostic line.
///
/// Used by: Mountain (diagnostics), Rest (`Boot/Main.ts`).
pub const Const: &str = "diagnostic:log";

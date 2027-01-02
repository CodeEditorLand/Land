//! # Store::Foundation::Vocabulary::IPC::Diagnostic::Get_Boot_Marks: wire method `diagnostic:getBootMarks`
//!
//! ## Contract
//!
//! - `Const`: `diagnostic:getBootMarks`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `diagnostic:getBootMarks`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`diagnostic`).
pub const Const: &str = "diagnostic:getBootMarks";

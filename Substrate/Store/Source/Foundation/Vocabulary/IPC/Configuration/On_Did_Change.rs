//! # Store::Foundation::Vocabulary::IPC::Configuration::On_Did_Change: wire method `configuration:onDidChange`
//!
//! ## Contract
//!
//! - `Const`: `configuration:onDidChange`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `configuration:onDidChange`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`configuration`).
pub const Const: &str = "configuration:onDidChange";

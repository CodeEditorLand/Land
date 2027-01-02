//! # Store::Foundation::Vocabulary::IPC::Configuration::Lookup: wire method `configuration:lookup`
//!
//! ## Contract
//!
//! - `Const`: `configuration:lookup`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `configuration:lookup`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`configuration`).
pub const Const: &str = "configuration:lookup";

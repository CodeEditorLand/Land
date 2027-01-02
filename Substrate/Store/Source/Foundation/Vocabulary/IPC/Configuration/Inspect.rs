//! # Store::Foundation::Vocabulary::IPC::Configuration::Inspect: wire method `configuration:inspect`
//!
//! ## Contract
//!
//! - `Const`: `configuration:inspect`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `configuration:inspect`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`configuration`).
pub const Const: &str = "configuration:inspect";

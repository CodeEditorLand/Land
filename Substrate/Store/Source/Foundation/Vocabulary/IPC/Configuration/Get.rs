//! # Store::Foundation::Vocabulary::IPC::Configuration::Get: wire method `configuration:get`
//!
//! ## Contract
//!
//! - `Const`: `configuration:get`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `configuration:get`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`configuration`).
pub const Const: &str = "configuration:get";

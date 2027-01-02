//! # Store::Foundation::Vocabulary::IPC::Environment::Get: wire method `environment:get`
//!
//! ## Contract
//!
//! - `Const`: `environment:get`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `environment:get`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`environment`).
pub const Const: &str = "environment:get";

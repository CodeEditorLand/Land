//! # Store::Foundation::Vocabulary::IPC::Configuration::Get_Value: wire method `configuration:getValue`
//!
//! ## Contract
//!
//! - `Const`: `configuration:getValue`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `configuration:getValue`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`configuration`).
pub const Const: &str = "configuration:getValue";

//! # Store::Foundation::Vocabulary::IPC::Logger::Set_Visibility: wire method `logger:setVisibility`
//!
//! ## Contract
//!
//! - `Const`: `logger:setVisibility`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:setVisibility`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:setVisibility";

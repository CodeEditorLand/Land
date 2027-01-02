//! # Store::Foundation::Vocabulary::IPC::Logger::Set_Level: wire method `logger:setLevel`
//!
//! ## Contract
//!
//! - `Const`: `logger:setLevel`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:setLevel`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:setLevel";

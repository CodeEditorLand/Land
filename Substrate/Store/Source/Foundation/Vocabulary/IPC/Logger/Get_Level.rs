//! # Store::Foundation::Vocabulary::IPC::Logger::Get_Level: wire method `logger:getLevel`
//!
//! ## Contract
//!
//! - `Const`: `logger:getLevel`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:getLevel`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:getLevel";

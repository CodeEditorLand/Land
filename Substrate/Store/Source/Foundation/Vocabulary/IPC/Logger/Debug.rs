//! # Store::Foundation::Vocabulary::IPC::Logger::Debug: wire method `logger:debug`
//!
//! ## Contract
//!
//! - `Const`: `logger:debug`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:debug`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:debug";

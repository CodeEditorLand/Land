//! # Store::Foundation::Vocabulary::IPC::Logger::Info: wire method `logger:info`
//!
//! ## Contract
//!
//! - `Const`: `logger:info`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:info`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:info";

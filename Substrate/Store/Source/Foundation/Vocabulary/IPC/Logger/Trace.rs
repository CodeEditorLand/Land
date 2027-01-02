//! # Store::Foundation::Vocabulary::IPC::Logger::Trace: wire method `logger:trace`
//!
//! ## Contract
//!
//! - `Const`: `logger:trace`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:trace`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:trace";

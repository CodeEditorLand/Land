//! # Store::Foundation::Vocabulary::IPC::Logger::Flush: wire method `logger:flush`
//!
//! ## Contract
//!
//! - `Const`: `logger:flush`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:flush`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:flush";

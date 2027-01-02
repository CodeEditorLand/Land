//! # Store::Foundation::Vocabulary::IPC::Logger::Get_Registered_Loggers: wire method `logger:getRegisteredLoggers`
//!
//! ## Contract
//!
//! - `Const`: `logger:getRegisteredLoggers`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `logger:getRegisteredLoggers`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`logger`).
pub const Const: &str = "logger:getRegisteredLoggers";

//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Latency: wire method `localPty:getLatency`
//!
//! ## Contract
//!
//! - `Const`: `localPty:getLatency`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:getLatency`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:getLatency";

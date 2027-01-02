//! # Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Performance_Marks: wire method `localPty:getPerformanceMarks`
//!
//! ## Contract
//!
//! - `Const`: `localPty:getPerformanceMarks`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `localPty:getPerformanceMarks`.
///
/// Used by: Mountain (`WindServiceHandlers/Terminal/TerminalRouter.rs`),
/// Wind (`localPty`).
pub const Const: &str = "localPty:getPerformanceMarks";

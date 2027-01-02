//! # Store::Foundation::Vocabulary::IPC::Process::Get_PID: wire method `process:getPid`
//!
//! ## Contract
//!
//! - `Const`: `process:getPid`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `process:getPid`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`process`).
pub const Const: &str = "process:getPid";

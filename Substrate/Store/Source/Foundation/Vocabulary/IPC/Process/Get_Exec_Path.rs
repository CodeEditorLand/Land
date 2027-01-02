//! # Store::Foundation::Vocabulary::IPC::Process::Get_Exec_Path: wire method `process:getExecPath`
//!
//! ## Contract
//!
//! - `Const`: `process:getExecPath`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `process:getExecPath`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`process`).
pub const Const: &str = "process:getExecPath";

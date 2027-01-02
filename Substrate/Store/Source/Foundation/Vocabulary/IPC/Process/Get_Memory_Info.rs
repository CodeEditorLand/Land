//! # Store::Foundation::Vocabulary::IPC::Process::Get_Memory_Info: wire method `process:getMemoryInfo`
//!
//! ## Contract
//!
//! - `Const`: `process:getMemoryInfo`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `process:getMemoryInfo`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`process`).
pub const Const: &str = "process:getMemoryInfo";

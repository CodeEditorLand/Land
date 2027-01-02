//! # Store::Foundation::Vocabulary::IPC::Process::Get_CPU_Info: wire method `process:getCpuInfo`
//!
//! ## Contract
//!
//! - `Const`: `process:getCpuInfo`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `process:getCpuInfo`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`process`).
pub const Const: &str = "process:getCpuInfo";

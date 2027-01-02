//! # Store::Foundation::Vocabulary::IPC::Process::Get_Arch: wire method `process:getArch`
//!
//! ## Contract
//!
//! - `Const`: `process:getArch`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `process:getArch`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`process`).
pub const Const: &str = "process:getArch";

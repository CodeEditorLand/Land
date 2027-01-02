//! # Store::Foundation::Vocabulary::IPC::Process::Get_Platform: wire method `process:getPlatform`
//!
//! ## Contract
//!
//! - `Const`: `process:getPlatform`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `process:getPlatform`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`process`).
pub const Const: &str = "process:getPlatform";

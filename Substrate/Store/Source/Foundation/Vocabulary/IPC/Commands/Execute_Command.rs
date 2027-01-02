//! # Store::Foundation::Vocabulary::IPC::Commands::Execute_Command: wire method `commands:executeCommand`
//!
//! ## Contract
//!
//! - `Const`: `commands:executeCommand`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `commands:executeCommand`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`commands`).
pub const Const: &str = "commands:executeCommand";

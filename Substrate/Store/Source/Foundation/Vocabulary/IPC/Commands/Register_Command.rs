//! # Store::Foundation::Vocabulary::IPC::Commands::Register_Command: wire method `commands:registerCommand`
//!
//! ## Contract
//!
//! - `Const`: `commands:registerCommand`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `commands:registerCommand`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`commands`).
pub const Const: &str = "commands:registerCommand";

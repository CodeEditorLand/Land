//! # Store::Foundation::Vocabulary::IPC::Commands::Get_Commands: wire method `commands:getCommands`
//!
//! ## Contract
//!
//! - `Const`: `commands:getCommands`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `commands:getCommands`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`commands`).
pub const Const: &str = "commands:getCommands";

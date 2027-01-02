//! # Store::Foundation::Vocabulary::IPC::Commands::Unregister_Command: wire method `commands:unregisterCommand`
//!
//! ## Contract
//!
//! - `Const`: `commands:unregisterCommand`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `commands:unregisterCommand`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`commands`).
pub const Const: &str = "commands:unregisterCommand";

//! # Store::Foundation::Vocabulary::IPC::Commands::Execute: wire method `commands:execute`
//!
//! ## Contract
//!
//! - `Const`: `commands:execute`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `commands:execute`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`commands`).
pub const Const: &str = "commands:execute";

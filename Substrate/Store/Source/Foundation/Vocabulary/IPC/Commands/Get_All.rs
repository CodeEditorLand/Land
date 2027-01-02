//! # Store::Foundation::Vocabulary::IPC::Commands::Get_All: wire method `commands:getAll`
//!
//! ## Contract
//!
//! - `Const`: `commands:getAll`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `commands:getAll`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`commands`).
pub const Const: &str = "commands:getAll";

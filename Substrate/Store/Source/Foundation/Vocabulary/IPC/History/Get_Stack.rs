//! # Store::Foundation::Vocabulary::IPC::History::Get_Stack: wire method `history:getStack`
//!
//! ## Contract
//!
//! - `Const`: `history:getStack`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `history:getStack`.
///
/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
pub const Const: &str = "history:getStack";

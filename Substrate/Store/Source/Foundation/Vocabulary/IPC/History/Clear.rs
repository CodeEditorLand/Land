//! # Store::Foundation::Vocabulary::IPC::History::Clear: wire method `history:clear`
//!
//! ## Contract
//!
//! - `Const`: `history:clear`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `history:clear`.
///
/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
pub const Const: &str = "history:clear";

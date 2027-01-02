//! # Store::Foundation::Vocabulary::IPC::History::Push: wire method `history:push`
//!
//! ## Contract
//!
//! - `Const`: `history:push`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `history:push`.
///
/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
pub const Const: &str = "history:push";

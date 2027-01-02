//! # Store::Foundation::Vocabulary::IPC::History::Go_Back: wire method `history:goBack`
//!
//! ## Contract
//!
//! - `Const`: `history:goBack`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `history:goBack`.
///
/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
pub const Const: &str = "history:goBack";

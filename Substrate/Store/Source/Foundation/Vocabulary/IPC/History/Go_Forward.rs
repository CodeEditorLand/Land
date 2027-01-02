//! # Store::Foundation::Vocabulary::IPC::History::Go_Forward: wire method `history:goForward`
//!
//! ## Contract
//!
//! - `Const`: `history:goForward`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `history:goForward`.
///
/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
pub const Const: &str = "history:goForward";

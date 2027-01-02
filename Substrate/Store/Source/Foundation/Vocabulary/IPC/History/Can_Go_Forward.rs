//! # Store::Foundation::Vocabulary::IPC::History::Can_Go_Forward: wire method `history:canGoForward`
//!
//! ## Contract
//!
//! - `Const`: `history:canGoForward`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `history:canGoForward`.
///
/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
pub const Const: &str = "history:canGoForward";

//! # Store::Foundation::Vocabulary::IPC::History::Can_Go_Back: wire method `history:canGoBack`
//!
//! ## Contract
//!
//! - `Const`: `history:canGoBack`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `history:canGoBack`.
///
/// Used by: Mountain (`WindServiceHandlers/History.rs`), Wind (`history`).
pub const Const: &str = "history:canGoBack";

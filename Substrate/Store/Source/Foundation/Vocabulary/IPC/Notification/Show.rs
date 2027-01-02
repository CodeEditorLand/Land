//! # Store::Foundation::Vocabulary::IPC::Notification::Show: wire method `notification:show`
//!
//! ## Contract
//!
//! - `Const`: `notification:show`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `notification:show`.
///
/// Used by: Mountain (`WindServiceHandlers/Notification.rs`), Wind
/// (`notification`).
pub const Const: &str = "notification:show";

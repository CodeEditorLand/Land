//! # Store::Foundation::Vocabulary::IPC::Notification::Show_Progress: wire method `notification:showProgress`
//!
//! ## Contract
//!
//! - `Const`: `notification:showProgress`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `notification:showProgress`.
///
/// Used by: Mountain (`WindServiceHandlers/Notification.rs`), Wind
/// (`notification`).
pub const Const: &str = "notification:showProgress";

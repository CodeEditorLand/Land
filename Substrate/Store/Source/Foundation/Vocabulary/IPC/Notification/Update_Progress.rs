//! # Store::Foundation::Vocabulary::IPC::Notification::Update_Progress: wire method `notification:updateProgress`
//!
//! ## Contract
//!
//! - `Const`: `notification:updateProgress`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `notification:updateProgress`.
///
/// Used by: Mountain (`WindServiceHandlers/Notification.rs`), Wind
/// (`notification`).
pub const Const: &str = "notification:updateProgress";

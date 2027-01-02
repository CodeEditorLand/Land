//! # Store::Foundation::Vocabulary::IPC::Notification::End_Progress: wire method `notification:endProgress`
//!
//! ## Contract
//!
//! - `Const`: `notification:endProgress`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `notification:endProgress`.
///
/// Used by: Mountain (`WindServiceHandlers/Notification.rs`), Wind
/// (`notification`).
pub const Const: &str = "notification:endProgress";

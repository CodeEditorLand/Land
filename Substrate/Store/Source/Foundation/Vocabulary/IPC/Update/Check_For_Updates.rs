//! # Store::Foundation::Vocabulary::IPC::Update::Check_For_Updates: wire method `update:checkForUpdates`
//!
//! ## Contract
//!
//! - `Const`: `update:checkForUpdates`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `update:checkForUpdates`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`update`).
pub const Const: &str = "update:checkForUpdates";

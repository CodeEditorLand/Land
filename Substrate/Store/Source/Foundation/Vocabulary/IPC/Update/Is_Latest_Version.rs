//! # Store::Foundation::Vocabulary::IPC::Update::Is_Latest_Version: wire method `update:isLatestVersion`
//!
//! ## Contract
//!
//! - `Const`: `update:isLatestVersion`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `update:isLatestVersion`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`update`).
pub const Const: &str = "update:isLatestVersion";

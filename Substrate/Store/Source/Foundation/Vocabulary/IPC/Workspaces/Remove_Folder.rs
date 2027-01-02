//! # Store::Foundation::Vocabulary::IPC::Workspaces::Remove_Folder: wire method `workspaces:removeFolder`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:removeFolder`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:removeFolder`.
///
/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
pub const Const: &str = "workspaces:removeFolder";

//! # Store::Foundation::Vocabulary::IPC::Workspaces::Remove_Recently_Opened: wire method `workspaces:removeRecentlyOpened`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:removeRecentlyOpened`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:removeRecentlyOpened`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
/// (`workspaces`).
pub const Const: &str = "workspaces:removeRecentlyOpened";

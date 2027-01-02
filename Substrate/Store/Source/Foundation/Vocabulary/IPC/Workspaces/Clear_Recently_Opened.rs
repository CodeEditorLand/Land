//! # Store::Foundation::Vocabulary::IPC::Workspaces::Clear_Recently_Opened: wire method `workspaces:clearRecentlyOpened`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:clearRecentlyOpened`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:clearRecentlyOpened`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
/// (`workspaces`).
pub const Const: &str = "workspaces:clearRecentlyOpened";

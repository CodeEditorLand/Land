//! # Store::Foundation::Vocabulary::IPC::Workspaces::Add_Recently_Opened: wire method `workspaces:addRecentlyOpened`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:addRecentlyOpened`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:addRecentlyOpened`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
/// (`workspaces`).
pub const Const: &str = "workspaces:addRecentlyOpened";

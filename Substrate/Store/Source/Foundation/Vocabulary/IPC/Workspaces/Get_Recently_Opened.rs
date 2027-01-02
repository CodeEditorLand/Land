//! # Store::Foundation::Vocabulary::IPC::Workspaces::Get_Recently_Opened: wire method `workspaces:getRecentlyOpened`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:getRecentlyOpened`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:getRecentlyOpened`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
/// (`workspaces`).
pub const Const: &str = "workspaces:getRecentlyOpened";

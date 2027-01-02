//! # Store::Foundation::Vocabulary::IPC::Workspaces::Get_Workspace_Folders: wire method `workspaces:getWorkspaceFolders`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:getWorkspaceFolders`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:getWorkspaceFolders`.
///
/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
pub const Const: &str = "workspaces:getWorkspaceFolders";

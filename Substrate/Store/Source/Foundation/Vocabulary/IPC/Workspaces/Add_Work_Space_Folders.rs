//! # Store::Foundation::Vocabulary::IPC::Workspaces::Add_Work_Space_Folders: wire method `workspaces:addWorkSpaceFolders`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:addWorkSpaceFolders`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:addWorkSpaceFolders`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
/// (`workspaces`).
pub const Const: &str = "workspaces:addWorkSpaceFolders";

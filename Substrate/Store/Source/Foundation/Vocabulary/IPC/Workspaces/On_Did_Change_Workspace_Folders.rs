//! # Store::Foundation::Vocabulary::IPC::Workspaces::On_Did_Change_Workspace_Folders: wire method `workspaces:onDidChangeWorkspaceFolders`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:onDidChangeWorkspaceFolders`; the IPC wire method
//!   this leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:onDidChangeWorkspaceFolders`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`workspaces`).
pub const Const: &str = "workspaces:onDidChangeWorkspaceFolders";

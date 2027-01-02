//! # Store::Foundation::Vocabulary::IPC::Workspaces::On_Did_Change_Workspace_Name: wire method `workspaces:onDidChangeWorkspaceName`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:onDidChangeWorkspaceName`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:onDidChangeWorkspaceName`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`workspaces`).
pub const Const: &str = "workspaces:onDidChangeWorkspaceName";

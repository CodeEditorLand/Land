//! # Store::Foundation::Vocabulary::IPC::Workspaces::Get_Workspace_Identifier: wire method `workspaces:getWorkspaceIdentifier`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:getWorkspaceIdentifier`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:getWorkspaceIdentifier`.
///
/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
pub const Const: &str = "workspaces:getWorkspaceIdentifier";

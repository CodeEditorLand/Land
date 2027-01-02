//! # Store::Foundation::Vocabulary::IPC::Workspaces::Get_Workspace: wire method `workspaces:getWorkspace`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:getWorkspace`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:getWorkspace`.
///
/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
pub const Const: &str = "workspaces:getWorkspace";

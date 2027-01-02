//! # Store::Foundation::Vocabulary::IPC::Workspaces::Get_Dirty_Workspaces: wire method `workspaces:getDirtyWorkspaces`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:getDirtyWorkspaces`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:getDirtyWorkspaces`.
///
/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
pub const Const: &str = "workspaces:getDirtyWorkspaces";

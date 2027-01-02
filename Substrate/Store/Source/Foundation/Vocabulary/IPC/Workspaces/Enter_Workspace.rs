//! # Store::Foundation::Vocabulary::IPC::Workspaces::Enter_Workspace: wire method `workspaces:enterWorkspace`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:enterWorkspace`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:enterWorkspace`.
///
/// Used by: Mountain (`WindServiceHandlers/Workspaces/EnterWorkSpace.rs`),
/// Wind (`workspaces`).
pub const Const: &str = "workspaces:enterWorkspace";

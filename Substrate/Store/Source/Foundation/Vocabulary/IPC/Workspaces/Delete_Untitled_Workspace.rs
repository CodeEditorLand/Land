//! # Store::Foundation::Vocabulary::IPC::Workspaces::Delete_Untitled_Workspace: wire method `workspaces:deleteUntitledWorkspace`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:deleteUntitledWorkspace`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:deleteUntitledWorkspace`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
/// (`workspaces`).
pub const Const: &str = "workspaces:deleteUntitledWorkspace";

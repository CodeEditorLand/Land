//! # Store::Foundation::Vocabulary::IPC::Workspaces::Create_Untitled_Workspace: wire method `workspaces:createUntitledWorkspace`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:createUntitledWorkspace`; the IPC wire method this
//!   leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:createUntitledWorkspace`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
/// (`workspaces`).
pub const Const: &str = "workspaces:createUntitledWorkspace";

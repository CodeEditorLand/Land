//! # Store::Foundation::Vocabulary::IPC::Workspaces::Add_Folder: wire method `workspaces:addFolder`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:addFolder`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:addFolder`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/Workspaces/WorkSpacesRouter.rs`), Wind
/// (`workspaces`).
pub const Const: &str = "workspaces:addFolder";

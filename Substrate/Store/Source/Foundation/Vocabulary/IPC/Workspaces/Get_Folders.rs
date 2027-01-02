//! # Store::Foundation::Vocabulary::IPC::Workspaces::Get_Folders: wire method `workspaces:getFolders`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:getFolders`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:getFolders`.
///
/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
pub const Const: &str = "workspaces:getFolders";

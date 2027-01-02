//! # Store::Foundation::Vocabulary::IPC::Workspaces::Get_Name: wire method `workspaces:getName`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:getName`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:getName`.
///
/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
pub const Const: &str = "workspaces:getName";

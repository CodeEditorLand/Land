//! # Store::Foundation::Vocabulary::IPC::Workspaces::Get_Work_Space_Name: wire method `workspaces:getWorkSpaceName`
//!
//! ## Contract
//!
//! - `Const`: `workspaces:getWorkSpaceName`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workspaces:getWorkSpaceName`.
///
/// Used by: Mountain (`WindServiceHandlers/?`), Wind (`workspaces`).
pub const Const: &str = "workspaces:getWorkSpaceName";

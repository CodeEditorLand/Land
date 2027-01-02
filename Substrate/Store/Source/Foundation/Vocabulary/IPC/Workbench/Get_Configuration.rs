//! # Store::Foundation::Vocabulary::IPC::Workbench::Get_Configuration: wire method `workbench:getConfiguration`
//!
//! ## Contract
//!
//! - `Const`: `workbench:getConfiguration`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workbench:getConfiguration`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`workbench`).
pub const Const: &str = "workbench:getConfiguration";

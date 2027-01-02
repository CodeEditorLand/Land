//! # Store::Foundation::Vocabulary::IPC::Working_Copy::Get_Dirty_Count: wire method `workingCopy:getDirtyCount`
//!
//! ## Contract
//!
//! - `Const`: `workingCopy:getDirtyCount`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workingCopy:getDirtyCount`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`workingCopy`).
pub const Const: &str = "workingCopy:getDirtyCount";

//! # Store::Foundation::Vocabulary::IPC::Working_Copy::Get_All_Dirty: wire method `workingCopy:getAllDirty`
//!
//! ## Contract
//!
//! - `Const`: `workingCopy:getAllDirty`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workingCopy:getAllDirty`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`workingCopy`).
pub const Const: &str = "workingCopy:getAllDirty";

//! # Store::Foundation::Vocabulary::IPC::Working_Copy::Is_Dirty: wire method `workingCopy:isDirty`
//!
//! ## Contract
//!
//! - `Const`: `workingCopy:isDirty`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workingCopy:isDirty`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`workingCopy`).
pub const Const: &str = "workingCopy:isDirty";

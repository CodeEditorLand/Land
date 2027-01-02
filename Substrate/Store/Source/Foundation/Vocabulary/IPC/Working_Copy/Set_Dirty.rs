//! # Store::Foundation::Vocabulary::IPC::Working_Copy::Set_Dirty: wire method `workingCopy:setDirty`
//!
//! ## Contract
//!
//! - `Const`: `workingCopy:setDirty`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `workingCopy:setDirty`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`workingCopy`).
pub const Const: &str = "workingCopy:setDirty";

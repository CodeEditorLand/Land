//! # Store::Foundation::Vocabulary::IPC::File_Managed_Settings::Get_Raw_Managed_Settings: wire method `fileManagedSettings:getRawManagedSettings`
//!
//! ## Contract
//!
//! - `Const`: `fileManagedSettings:getRawManagedSettings`; the IPC wire method
//!   this leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `fileManagedSettings:getRawManagedSettings`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/ManagedSettings/FileGetRaw.rs`), Wind
/// (`fileManagedSettings`).
pub const Const: &str = "fileManagedSettings:getRawManagedSettings";

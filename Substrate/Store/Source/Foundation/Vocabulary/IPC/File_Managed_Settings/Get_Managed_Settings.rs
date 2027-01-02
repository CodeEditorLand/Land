//! # Store::Foundation::Vocabulary::IPC::File_Managed_Settings::Get_Managed_Settings: wire method `fileManagedSettings:getManagedSettings`
//!
//! ## Contract
//!
//! - `Const`: `fileManagedSettings:getManagedSettings`; the IPC wire method
//!   this leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `fileManagedSettings:getManagedSettings`.
///
/// Used by: Mountain
/// (`WindServiceHandlers/ManagedSettings/FileGetManaged.rs`), Wind
/// (`fileManagedSettings`).
pub const Const: &str = "fileManagedSettings:getManagedSettings";

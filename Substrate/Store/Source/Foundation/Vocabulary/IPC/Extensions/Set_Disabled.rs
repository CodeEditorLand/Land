//! # Store::Foundation::Vocabulary::IPC::Extensions::Set_Disabled: the method that pushes the disabled-extension list to Mountain
//!
//! ## Contract
//!
//! - `Const`: `extensions:setDisabled`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The method that pushes the disabled-extension list to Mountain.
///
/// Used by: Mountain (extension registry), Rest (`Enablement/Store.ts`,
/// `Enablement/Remove.ts`).
pub const Const: &str = "extensions:setDisabled";

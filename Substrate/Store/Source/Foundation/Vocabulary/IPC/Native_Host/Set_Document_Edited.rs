//! # Store::Foundation::Vocabulary::IPC::Native_Host::Set_Document_Edited: wire method `nativeHost:setDocumentEdited`
//!
//! ## Contract
//!
//! - `Const`: `nativeHost:setDocumentEdited`; the IPC wire method this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `nativeHost:setDocumentEdited`.
///
/// Used by: Mountain (`WindServiceHandlers/NativeHost/Router.rs`), Wind
/// (`nativeHost`).
pub const Const: &str = "nativeHost:setDocumentEdited";

//! # Store::Foundation::Vocabulary::IPC::Text_File::Read: wire method `textFile:read`
//!
//! ## Contract
//!
//! - `Const`: `textFile:read`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `textFile:read`.
///
/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
/// (`textFile`).
pub const Const: &str = "textFile:read";

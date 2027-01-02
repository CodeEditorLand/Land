//! # Store::Foundation::Vocabulary::IPC::Text_File::Write: wire method `textFile:write`
//!
//! ## Contract
//!
//! - `Const`: `textFile:write`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `textFile:write`.
///
/// Used by: Mountain (`WindServiceHandlers/Model/ModelRouter.rs`), Wind
/// (`textFile`).
pub const Const: &str = "textFile:write";

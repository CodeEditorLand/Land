//! # Store::Foundation::Vocabulary::IPC::Text_File::Save: wire method `textFile:save`
//!
//! ## Contract
//!
//! - `Const`: `textFile:save`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `textFile:save`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`textFile`).
pub const Const: &str = "textFile:save";

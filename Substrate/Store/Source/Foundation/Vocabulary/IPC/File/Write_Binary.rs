//! # Store::Foundation::Vocabulary::IPC::File::Write_Binary: wire method `file:writeBinary`
//!
//! ## Contract
//!
//! - `Const`: `file:writeBinary`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:writeBinary`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:writeBinary";

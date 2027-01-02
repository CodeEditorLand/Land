//! # Store::Foundation::Vocabulary::IPC::File::Read_Binary: wire method `file:readBinary`
//!
//! ## Contract
//!
//! - `Const`: `file:readBinary`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:readBinary`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:readBinary";

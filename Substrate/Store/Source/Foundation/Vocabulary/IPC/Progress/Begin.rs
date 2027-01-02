//! # Store::Foundation::Vocabulary::IPC::Progress::Begin: wire method `progress:begin`
//!
//! ## Contract
//!
//! - `Const`: `progress:begin`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `progress:begin`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`progress`).
pub const Const: &str = "progress:begin";

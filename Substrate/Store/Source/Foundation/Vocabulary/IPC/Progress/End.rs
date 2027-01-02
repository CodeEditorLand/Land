//! # Store::Foundation::Vocabulary::IPC::Progress::End: wire method `progress:end`
//!
//! ## Contract
//!
//! - `Const`: `progress:end`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `progress:end`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`progress`).
pub const Const: &str = "progress:end";

//! # Store::Foundation::Vocabulary::IPC::Progress::Report: wire method `progress:report`
//!
//! ## Contract
//!
//! - `Const`: `progress:report`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `progress:report`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`progress`).
pub const Const: &str = "progress:report";

//! # Store::Foundation::Vocabulary::IPC::Output::Append: wire method `output:append`
//!
//! ## Contract
//!
//! - `Const`: `output:append`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `output:append`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`output`).
pub const Const: &str = "output:append";

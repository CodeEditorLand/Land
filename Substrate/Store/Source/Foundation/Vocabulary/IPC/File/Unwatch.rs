//! # Store::Foundation::Vocabulary::IPC::File::Unwatch: wire method `file:unwatch`
//!
//! ## Contract
//!
//! - `Const`: `file:unwatch`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `file:unwatch`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`file`).
pub const Const: &str = "file:unwatch";

//! # Store::Foundation::Vocabulary::IPC::Encryption::Decrypt: wire method `encryption:decrypt`
//!
//! ## Contract
//!
//! - `Const`: `encryption:decrypt`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `encryption:decrypt`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`encryption`).
pub const Const: &str = "encryption:decrypt";

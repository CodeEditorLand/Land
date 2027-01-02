//! # Store::Foundation::Vocabulary::IPC::Encryption::Encrypt: wire method `encryption:encrypt`
//!
//! ## Contract
//!
//! - `Const`: `encryption:encrypt`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `encryption:encrypt`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`encryption`).
pub const Const: &str = "encryption:encrypt";

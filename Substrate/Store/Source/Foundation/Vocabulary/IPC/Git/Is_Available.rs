//! # Store::Foundation::Vocabulary::IPC::Git::Is_Available: wire method `git:isAvailable`
//!
//! ## Contract
//!
//! - `Const`: `git:isAvailable`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `git:isAvailable`.
///
/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
pub const Const: &str = "git:isAvailable";

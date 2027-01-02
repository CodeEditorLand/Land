//! # Store::Foundation::Vocabulary::IPC::Git::Cancel: wire method `git:cancel`
//!
//! ## Contract
//!
//! - `Const`: `git:cancel`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `git:cancel`.
///
/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
pub const Const: &str = "git:cancel";

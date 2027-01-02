//! # Store::Foundation::Vocabulary::IPC::Git::Exec: wire method `git:exec`
//!
//! ## Contract
//!
//! - `Const`: `git:exec`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `git:exec`.
///
/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
pub const Const: &str = "git:exec";

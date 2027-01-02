//! # Store::Foundation::Vocabulary::IPC::Git::Push: wire method `git:push`
//!
//! ## Contract
//!
//! - `Const`: `git:push`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `git:push`.
///
/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
pub const Const: &str = "git:push";

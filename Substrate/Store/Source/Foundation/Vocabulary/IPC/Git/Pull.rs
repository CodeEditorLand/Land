//! # Store::Foundation::Vocabulary::IPC::Git::Pull: wire method `git:pull`
//!
//! ## Contract
//!
//! - `Const`: `git:pull`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `git:pull`.
///
/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
pub const Const: &str = "git:pull";

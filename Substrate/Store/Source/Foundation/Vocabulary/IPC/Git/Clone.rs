//! # Store::Foundation::Vocabulary::IPC::Git::Clone: wire method `git:clone`
//!
//! ## Contract
//!
//! - `Const`: `git:clone`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `git:clone`.
///
/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
pub const Const: &str = "git:clone";

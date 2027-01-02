//! # Store::Foundation::Vocabulary::IPC::Git::Checkout: wire method `git:checkout`
//!
//! ## Contract
//!
//! - `Const`: `git:checkout`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `git:checkout`.
///
/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
pub const Const: &str = "git:checkout";

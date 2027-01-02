//! # Store::Foundation::Vocabulary::IPC::Git::Rev_Parse: wire method `git:revParse`
//!
//! ## Contract
//!
//! - `Const`: `git:revParse`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `git:revParse`.
///
/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
pub const Const: &str = "git:revParse";

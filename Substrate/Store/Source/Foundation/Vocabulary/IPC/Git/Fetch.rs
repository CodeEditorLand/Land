//! # Store::Foundation::Vocabulary::IPC::Git::Fetch: wire method `git:fetch`
//!
//! ## Contract
//!
//! - `Const`: `git:fetch`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `git:fetch`.
///
/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
pub const Const: &str = "git:fetch";

//! # Store::Foundation::Vocabulary::IPC::Git::Rev_List_Count: wire method `git:revListCount`
//!
//! ## Contract
//!
//! - `Const`: `git:revListCount`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `git:revListCount`.
///
/// Used by: Mountain (`WindServiceHandlers/Git/Router.rs`), Wind (`git`).
pub const Const: &str = "git:revListCount";

//! # Store::Foundation::Vocabulary::IPC::Auth::Remove_Session: wire method `auth:removeSession`
//!
//! ## Contract
//!
//! - `Const`: `auth:removeSession`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `auth:removeSession`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`auth`).
pub const Const: &str = "auth:removeSession";

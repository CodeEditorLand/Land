//! # Store::Foundation::Vocabulary::IPC::Auth::Create_Session: wire method `auth:createSession`
//!
//! ## Contract
//!
//! - `Const`: `auth:createSession`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `auth:createSession`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`auth`).
pub const Const: &str = "auth:createSession";

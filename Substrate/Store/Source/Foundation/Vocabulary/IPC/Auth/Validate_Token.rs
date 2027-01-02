//! # Store::Foundation::Vocabulary::IPC::Auth::Validate_Token: wire method `auth:validateToken`
//!
//! ## Contract
//!
//! - `Const`: `auth:validateToken`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `auth:validateToken`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`auth`).
pub const Const: &str = "auth:validateToken";

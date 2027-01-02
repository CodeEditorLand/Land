//! # Store::Foundation::Vocabulary::IPC::Auth::Get_Sessions: wire method `auth:getSessions`
//!
//! ## Contract
//!
//! - `Const`: `auth:getSessions`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `auth:getSessions`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`auth`).
pub const Const: &str = "auth:getSessions";

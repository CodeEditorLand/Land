//! # Store::Foundation::Vocabulary::IPC::GitHub::Request: wire method `github:request`
//!
//! ## Contract
//!
//! - `Const`: `github:request`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `github:request`.
///
/// Used by: Mountain (`WindServiceHandlers/GitHub/Request.rs`), Wind
/// (`github`).
pub const Const: &str = "github:request";

//! # Store::Foundation::Vocabulary::IPC::GitHub::Cancel_Request: wire method `github:cancelRequest`
//!
//! ## Contract
//!
//! - `Const`: `github:cancelRequest`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `github:cancelRequest`.
///
/// Used by: Mountain (`WindServiceHandlers/GitHub/CancelRequest.rs`), Wind
/// (`github`).
pub const Const: &str = "github:cancelRequest";

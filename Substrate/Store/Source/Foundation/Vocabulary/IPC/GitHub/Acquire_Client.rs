//! # Store::Foundation::Vocabulary::IPC::GitHub::Acquire_Client: wire method `github:acquireClient`
//!
//! ## Contract
//!
//! - `Const`: `github:acquireClient`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `github:acquireClient`.
///
/// Used by: Mountain (`WindServiceHandlers/GitHub/AcquireClient.rs`), Wind
/// (`github`).
pub const Const: &str = "github:acquireClient";

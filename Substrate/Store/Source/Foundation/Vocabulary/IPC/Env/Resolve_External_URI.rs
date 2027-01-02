//! # Store::Foundation::Vocabulary::IPC::Env::Resolve_External_URI: wire method `env:resolveExternalUri`
//!
//! ## Contract
//!
//! - `Const`: `env:resolveExternalUri`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `env:resolveExternalUri`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`env`).
pub const Const: &str = "env:resolveExternalUri";

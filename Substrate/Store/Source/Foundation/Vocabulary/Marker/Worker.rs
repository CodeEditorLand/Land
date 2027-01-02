//! # Store::Foundation::Vocabulary::Marker::Worker: the worker-URL marker in rewritten worker callers
//!
//! ## Contract
//!
//! - `Const`: `/* __LAND_WORKER_URLS_REWRITTEN__ */`; the marker this leaf
//!   names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The worker-URL marker in rewritten worker callers.
///
/// Used by: Rest (`Rewrite::Resource::Worker`).
pub const Const: &str = "/* __LAND_WORKER_URLS_REWRITTEN__ */";

//! # Store::Foundation::Vocabulary::IPC::Search::Clear_Cache: wire method `search:clearCache`
//!
//! ## Contract
//!
//! - `Const`: `search:clearCache`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `search:clearCache`.
///
/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
/// (`search`).
pub const Const: &str = "search:clearCache";

//! # Store::Foundation::Vocabulary::IPC::Search::Search_File: wire method `search:searchFile`
//!
//! ## Contract
//!
//! - `Const`: `search:searchFile`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `search:searchFile`.
///
/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
/// (`search`).
pub const Const: &str = "search:searchFile";

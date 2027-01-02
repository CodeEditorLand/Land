//! # Store::Foundation::Vocabulary::IPC::Search::Text_Search: wire method `search:textSearch`
//!
//! ## Contract
//!
//! - `Const`: `search:textSearch`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `search:textSearch`.
///
/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
/// (`search`).
pub const Const: &str = "search:textSearch";

//! # Store::Foundation::Vocabulary::IPC::Search::Search_Text: wire method `search:searchText`
//!
//! ## Contract
//!
//! - `Const`: `search:searchText`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `search:searchText`.
///
/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
/// (`search`).
pub const Const: &str = "search:searchText";

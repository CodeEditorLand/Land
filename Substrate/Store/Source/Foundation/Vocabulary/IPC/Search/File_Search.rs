//! # Store::Foundation::Vocabulary::IPC::Search::File_Search: wire method `search:fileSearch`
//!
//! ## Contract
//!
//! - `Const`: `search:fileSearch`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `search:fileSearch`.
///
/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
/// (`search`).
pub const Const: &str = "search:fileSearch";

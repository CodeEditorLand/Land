//! # Store::Foundation::Vocabulary::IPC::Search::On_Did_Change_Result: wire method `search:onDidChangeResult`
//!
//! ## Contract
//!
//! - `Const`: `search:onDidChangeResult`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `search:onDidChangeResult`.
///
/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
/// (`search`).
pub const Const: &str = "search:onDidChangeResult";

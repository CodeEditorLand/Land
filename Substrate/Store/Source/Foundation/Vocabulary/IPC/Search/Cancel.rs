//! # Store::Foundation::Vocabulary::IPC::Search::Cancel: wire method `search:cancel`
//!
//! ## Contract
//!
//! - `Const`: `search:cancel`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `search:cancel`.
///
/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
/// (`search`).
pub const Const: &str = "search:cancel";

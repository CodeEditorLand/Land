//! # Store::Foundation::Vocabulary::IPC::Search::Find_In_Files: wire method `search:findInFiles`
//!
//! ## Contract
//!
//! - `Const`: `search:findInFiles`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `search:findInFiles`.
///
/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
/// (`search`).
pub const Const: &str = "search:findInFiles";

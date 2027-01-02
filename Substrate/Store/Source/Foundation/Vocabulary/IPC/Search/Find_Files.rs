//! # Store::Foundation::Vocabulary::IPC::Search::Find_Files: wire method `search:findFiles`
//!
//! ## Contract
//!
//! - `Const`: `search:findFiles`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `search:findFiles`.
///
/// Used by: Mountain (`WindServiceHandlers/Search/SearchRouter.rs`), Wind
/// (`search`).
pub const Const: &str = "search:findFiles";

//! # Store::Foundation::Vocabulary::IPC::Languages::Get_All: wire method `languages:getAll`
//!
//! ## Contract
//!
//! - `Const`: `languages:getAll`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `languages:getAll`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`languages`).
pub const Const: &str = "languages:getAll";

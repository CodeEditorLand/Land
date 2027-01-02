//! # Store::Foundation::Vocabulary::IPC::Decorations::Get_Many: wire method `decorations:getMany`
//!
//! ## Contract
//!
//! - `Const`: `decorations:getMany`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `decorations:getMany`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`decorations`).
pub const Const: &str = "decorations:getMany";

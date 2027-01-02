//! # Store::Foundation::Vocabulary::IPC::Debug::Add_Breakpoints: wire method `debug:addBreakpoints`
//!
//! ## Contract
//!
//! - `Const`: `debug:addBreakpoints`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `debug:addBreakpoints`.
///
/// Used by: Mountain (`WindServiceHandlers/Debug.rs`), Wind (`debug`).
pub const Const: &str = "debug:addBreakpoints";

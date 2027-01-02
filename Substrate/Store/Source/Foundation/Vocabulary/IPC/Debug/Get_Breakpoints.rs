//! # Store::Foundation::Vocabulary::IPC::Debug::Get_Breakpoints: wire method `debug:getBreakpoints`
//!
//! ## Contract
//!
//! - `Const`: `debug:getBreakpoints`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `debug:getBreakpoints`.
///
/// Used by: Mountain (`WindServiceHandlers/Debug.rs`), Wind (`debug`).
pub const Const: &str = "debug:getBreakpoints";

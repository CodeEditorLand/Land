//! # Store::Foundation::Vocabulary::IPC::Debug::Remove_Breakpoints: wire method `debug:removeBreakpoints`
//!
//! ## Contract
//!
//! - `Const`: `debug:removeBreakpoints`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `debug:removeBreakpoints`.
///
/// Used by: Mountain (`WindServiceHandlers/Debug.rs`), Wind (`debug`).
pub const Const: &str = "debug:removeBreakpoints";

//! # Store::Foundation::Vocabulary::IPC::Tasks::Execute_Task: wire method `tasks:executeTask`
//!
//! ## Contract
//!
//! - `Const`: `tasks:executeTask`; the IPC wire method this leaf names. The
//!   item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `tasks:executeTask`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`tasks`).
pub const Const: &str = "tasks:executeTask";

//! # Store::Foundation::Vocabulary::IPC::Tasks::Get_Tasks: wire method `tasks:getTasks`
//!
//! ## Contract
//!
//! - `Const`: `tasks:getTasks`; the IPC wire method this leaf names. The item
//!   documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `tasks:getTasks`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`tasks`).
pub const Const: &str = "tasks:getTasks";

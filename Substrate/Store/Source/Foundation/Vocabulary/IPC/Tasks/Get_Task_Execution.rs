//! # Store::Foundation::Vocabulary::IPC::Tasks::Get_Task_Execution: wire method `tasks:getTaskExecution`
//!
//! ## Contract
//!
//! - `Const`: `tasks:getTaskExecution`; the IPC wire method this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Wire method `tasks:getTaskExecution`.
///
/// Used by: Mountain (`WindServiceHandlers/DispatchMatch.rs`), Wind
/// (`tasks`).
pub const Const: &str = "tasks:getTaskExecution";

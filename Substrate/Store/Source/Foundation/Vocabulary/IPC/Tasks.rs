//! # Store::Foundation::Vocabulary::IPC::Tasks: the `tasks` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Tasks` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Execute_Task;
pub mod Get_Task_Execution;
pub mod Get_Tasks;

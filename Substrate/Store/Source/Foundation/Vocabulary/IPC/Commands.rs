//! # Store::Foundation::Vocabulary::IPC::Commands: the `commands` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Commands` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Execute;
pub mod Execute_Command;
pub mod Get_All;
pub mod Get_Commands;
pub mod On_Did_Execute_Command;
pub mod On_Did_Register_Command;
pub mod Register_Command;
pub mod Unregister_Command;

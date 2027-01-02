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

#[path = "Commands/Execute.rs"]
pub mod Execute;

#[path = "Commands/Execute_Command.rs"]
pub mod Execute_Command;

#[path = "Commands/Get_All.rs"]
pub mod Get_All;

#[path = "Commands/Get_Commands.rs"]
pub mod Get_Commands;

#[path = "Commands/On_Did_Execute_Command.rs"]
pub mod On_Did_Execute_Command;

#[path = "Commands/On_Did_Register_Command.rs"]
pub mod On_Did_Register_Command;

#[path = "Commands/Register_Command.rs"]
pub mod Register_Command;

#[path = "Commands/Unregister_Command.rs"]
pub mod Unregister_Command;

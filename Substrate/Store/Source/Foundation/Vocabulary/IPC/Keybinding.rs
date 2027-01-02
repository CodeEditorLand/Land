//! # Store::Foundation::Vocabulary::IPC::Keybinding: the `keybinding` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Keybinding` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Keybinding/Add.rs"]
pub mod Add;

#[path = "Keybinding/Evaluate_When.rs"]
pub mod Evaluate_When;

#[path = "Keybinding/Get_All.rs"]
pub mod Get_All;

#[path = "Keybinding/Lookup.rs"]
pub mod Lookup;

#[path = "Keybinding/Remove.rs"]
pub mod Remove;

#[path = "Keybinding/Resolve.rs"]
pub mod Resolve;

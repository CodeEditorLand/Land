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

pub mod Add;
pub mod Evaluate_When;
pub mod Get_All;
pub mod Lookup;
pub mod Remove;
pub mod Resolve;

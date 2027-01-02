//! # Store::Foundation::Vocabulary::IPC::Mountain: the Mountain invoke command
//!
//! ## Contract
//!
//! - Declares the leaves of the `Mountain` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Mountain/Invoke.rs"]
pub mod Invoke;

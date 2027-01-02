//! # Store::Foundation::Vocabulary::IPC::Progress: the `progress` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Progress` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Begin;
pub mod End;
pub mod Report;

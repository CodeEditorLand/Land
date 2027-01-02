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

#[path = "Progress/Begin.rs"]
pub mod Begin;

#[path = "Progress/End.rs"]
pub mod End;

#[path = "Progress/Report.rs"]
pub mod Report;

//! # Store::Foundation::Vocabulary::IPC::Lifecycle: the `lifecycle` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Lifecycle` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Advance_Phase;
pub mod Get_Phase;
pub mod When_Phase;
pub mod Set_Phase;
pub mod Request_Shutdown;

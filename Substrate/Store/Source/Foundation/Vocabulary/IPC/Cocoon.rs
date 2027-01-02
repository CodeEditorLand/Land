//! # Store::Foundation::Vocabulary::IPC::Cocoon: the `cocoon` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Cocoon` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Cocoon/Extension_Host_Message.rs"]
pub mod Extension_Host_Message;

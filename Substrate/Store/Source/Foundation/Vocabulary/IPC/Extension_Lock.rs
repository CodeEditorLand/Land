//! # Store::Foundation::Vocabulary::IPC::Extension_Lock: the `extensionLock` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Extension_Lock` IPC namespace category; each
//!   leaf holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Acquire;
pub mod Release;

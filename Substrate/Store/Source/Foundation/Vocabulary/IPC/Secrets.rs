//! # Store::Foundation::Vocabulary::IPC::Secrets: the `secrets` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Secrets` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Secrets/Workbench.rs"]
pub mod Workbench;

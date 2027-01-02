//! # Store::Foundation::Vocabulary::IPC::Encryption: the `encryption` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Encryption` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Encryption/Decrypt.rs"]
pub mod Decrypt;

#[path = "Encryption/Encrypt.rs"]
pub mod Encrypt;

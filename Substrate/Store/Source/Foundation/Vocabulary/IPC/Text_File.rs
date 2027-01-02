//! # Store::Foundation::Vocabulary::IPC::Text_File: the `textFile` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Text_File` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Read;
pub mod Save;
pub mod Write;

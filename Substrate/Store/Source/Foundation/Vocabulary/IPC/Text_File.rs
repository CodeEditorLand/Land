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

#[path = "Text_File/Read.rs"]
pub mod Read;

#[path = "Text_File/Save.rs"]
pub mod Save;

#[path = "Text_File/Write.rs"]
pub mod Write;

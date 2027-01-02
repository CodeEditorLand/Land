//! # Store::Foundation::Vocabulary::IPC::Native: the `native` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Native` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Open_External;
pub mod Show_Item_In_Folder;
